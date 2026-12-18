//! Property change listeners
//!
//! A [`PropertyListener`] registers a CoreAudio property listener callback that
//! reads the new property value and sends it over an internal channel
//! Callers can poll non-blocking with [`latest`](PropertyListener::latest),
//! drain all pending events with
//! [`all_since_last_check`](PropertyListener::all_since_last_check), or block
//! until a change arrives with
//! [`block_until_change`](PropertyListener::block_until_change)
//!
//! A [`StatelessPropertyListener`] works the same way, but only reports that
//! the property changed
//! It never reads the new value, so a change costs no extra call to CoreAudio
//!
//! A [`CallbackListener`] instead hands every change straight to a closure on
//! CoreAudio's notification thread, so nothing has to wait on a thread for it
//! A [`CustomCallbackListener`] does the same for a custom property
//!
//! Dropping any of them automatically removes the CoreAudio listener

#![allow(unsafe_code)]

// ---- Imports --------
use crate::errors::OSStatus;
use crate::{
    Global, Property,
    data_types::{CustomPropertyDataType, CustomValue, PropertySize},
    errors::{CoreAudioError, ErrorKind, OSStatusCheck},
    object::get_property_internal,
    property::{Listenable, NoExtra, Qualifier, ReadWrite},
    read::{read_bytes, read_custom},
};
use objc2_core_audio::{
    AudioObjectAddPropertyListener, AudioObjectID, AudioObjectPropertyAddress,
    AudioObjectRemovePropertyListener,
};
use std::ptr::NonNull;
use std::{
    ffi::c_void,
    marker::PhantomData,
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    time::Duration,
};

// ---- Structs ------------

/// Listener data that every listener shares
struct Listener<D, A> {
    /// `AudioObjectID` this listener is registered on
    id: AudioObjectID,
    /// Property address registered with CoreAudio
    address: AudioObjectPropertyAddress,
    _device: PhantomData<D>,
    _access: PhantomData<A>,
}

impl<D, A> Listener<D, A> {
    fn new(id: AudioObjectID, address: AudioObjectPropertyAddress) -> Self {
        Self {
            id,
            address,
            _device: PhantomData,
            _access: PhantomData,
        }
    }
}

/// Data shared between the listener registration site and the C callback
///
/// Boxed and passed through the `*mut c_void` client-data pointer registered
/// with CoreAudio
/// The callback recovers this by casting back from the pointer
struct ClientCallbackData<T> {
    /// The size of the data
    size: PropertySize,
    /// Function that deserialises raw bytes into a value of type `T`
    read: fn(&[u8]) -> Result<T, CoreAudioError>,
    /// Sending end of the MPSC channel; the callback sends new values here
    sender: Sender<T>,
}

/// Data shared between the listener registration site and the C callback
///
/// Boxed and passed through the `*mut c_void` client-data pointer registered
/// with CoreAudio
/// The callback recovers this by casting back from the pointer
struct StatelessClientCallbackData {
    /// Sending end of the MPSC channel; the callback sends a `()` here on each change
    sender: Sender<()>,
}

/// Watches a CoreAudio property for changes and delivers new values over a channel
///
/// The type parameters carry compile-time information about the property:
/// - `T` — the Rust value type of the property
/// - `D` — the object kind the property belongs to (`Device`, `Stream`, etc)
/// - `A` — the access mode (`ReadOnly` or `ReadWrite`)
///
/// Obtain a `PropertyListener` by calling `add_listener` on an [`AudioObject`](crate::AudioObject)
pub struct PropertyListener<T, D, A> {
    /// The listener information
    listener: Listener<D, A>,
    /// Shared callback context; kept alive for the duration of the listener
    callback_client_data: *mut ClientCallbackData<T>,
    /// Receiving end of the MPSC channel fed by the CoreAudio callback
    receiver: Receiver<T>,
}

impl<T, D, A> Drop for PropertyListener<T, D, A> {
    fn drop(&mut self) {
        unsafe {
            AudioObjectRemovePropertyListener(
                self.listener.id,
                NonNull::from(&self.listener.address),
                Some(io_callback::<T, D, A>),
                self.callback_client_data as *mut c_void,
            );
            drop(Box::from_raw(self.callback_client_data));
        }
    }
}

impl<T, D, A> PropertyListener<T, D, A> {
    /// Registers a property listener on the object identified by `id`
    ///
    /// `read` is the deserialisation function taken from the `Property` constant
    /// and is called inside the CoreAudio callback each time the property changes
    pub(crate) fn try_new(
        id: AudioObjectID,
        size: PropertySize,
        address: AudioObjectPropertyAddress,
        read: fn(&[u8]) -> Result<T, CoreAudioError>,
    ) -> Result<Self, CoreAudioError> {
        let (sender, receiver) = mpsc::channel::<T>();

        let callback_client_data =
            Box::into_raw(Box::new(ClientCallbackData { size, read, sender }));

        let status = unsafe {
            AudioObjectAddPropertyListener(
                id,
                NonNull::from(&address),
                Some(io_callback::<T, D, A>),
                callback_client_data as *mut c_void,
            )
            .check()
        };

        if let Err(error) = status {
            // Never registered, so nothing else holds the pointer
            drop(unsafe { Box::from_raw(callback_client_data) });
            return Err(error);
        }

        Ok(Self {
            listener: Listener::new(id, address),
            callback_client_data,
            receiver,
        })
    }

    /// Unregisters the listener and releases all associated resources
    ///
    /// Equivalent to dropping `self`; provided for explicit, readable teardown
    pub fn remove(self) {
        drop(self);
    }

    /// Returns the most recent property value received since the last call,
    /// or `None` if no change has occurred
    ///
    /// Does not block
    /// Discards all but the last queued value
    pub fn latest(&self) -> Option<T> {
        self.receiver.try_iter().last()
    }

    /// Drains and returns all property values received since the last call
    ///
    /// Does not block
    /// Returns an empty `Vec` if no changes have occurred
    pub fn all_since_last_check(&self) -> Vec<T> {
        self.receiver.try_iter().collect()
    }

    /// Blocks the calling thread until the property changes, then returns the
    /// new value
    ///
    /// Returns [`ErrorKind::ListenerHangUp`] if the internal channel is closed
    pub fn block_until_change(&self) -> Result<T, CoreAudioError> {
        match self.receiver.recv() {
            Ok(value) => Ok(value),
            Err(_) => Err(CoreAudioError::from_error_kind(ErrorKind::ListenerHangUp)),
        }
    }

    /// Blocks until a property change arrives or `duration` elapses
    ///
    /// Returns [`ErrorKind::ListenerTimeout`] on timeout and
    /// [`ErrorKind::ListenerHangUp`] if the internal channel is closed
    pub fn block_for_duration(&self, duration: Duration) -> Result<T, CoreAudioError> {
        match self.receiver.recv_timeout(duration) {
            Ok(value) => Ok(value),
            Err(error) => match error {
                RecvTimeoutError::Timeout => {
                    Err(CoreAudioError::from_error_kind(ErrorKind::ListenerTimeout))
                }
                RecvTimeoutError::Disconnected => {
                    Err(CoreAudioError::from_error_kind(ErrorKind::ListenerHangUp))
                }
            },
        }
    }
}

/// Watches a CoreAudio property for changes without reading its new value
///
/// Use this over a [`PropertyListener`] when it only matters that the property
/// changed, since it skips the call to CoreAudio that reads the value
///
/// The type parameters carry compile-time information about the property:
/// - `D` — the object kind the property belongs to (`Device`, `Stream`, etc)
/// - `A` — the access mode (`ReadOnly` or `ReadWrite`)
///
/// Obtain a `StatelessPropertyListener` by calling `add_stateless_listener` on
/// an [`AudioObject`](crate::AudioObject)
/// Dropping it removes the listener
pub struct StatelessPropertyListener<D, A> {
    /// The listener information
    listener: Listener<D, A>,
    /// Shared callback context; kept alive for the duration of the listener
    callback_client_data: *mut StatelessClientCallbackData,
    /// Receiving end of the MPSC channel fed by the CoreAudio callback
    receiver: Receiver<()>,
}

impl<D, A> Drop for StatelessPropertyListener<D, A> {
    fn drop(&mut self) {
        unsafe {
            AudioObjectRemovePropertyListener(
                self.listener.id,
                NonNull::from(&self.listener.address),
                Some(stateless_io_callback),
                self.callback_client_data as *mut c_void,
            );
            drop(Box::from_raw(self.callback_client_data));
        }
    }
}

impl<D, A> StatelessPropertyListener<D, A> {
    /// Registers a property listener on the object identified by `id`
    ///
    /// Only the address is needed, because the property is never read
    pub(crate) fn try_new(
        id: AudioObjectID,
        address: AudioObjectPropertyAddress,
    ) -> Result<Self, CoreAudioError> {
        let (sender, receiver) = mpsc::channel::<()>();

        let callback_client_data =
            Box::into_raw(Box::new(StatelessClientCallbackData { sender }));

        let status = unsafe {
            AudioObjectAddPropertyListener(
                id,
                NonNull::from(&address),
                Some(stateless_io_callback),
                callback_client_data as *mut c_void,
            )
            .check()
        };

        if let Err(error) = status {
            // Never registered, so nothing else holds the pointer
            drop(unsafe { Box::from_raw(callback_client_data) });
            return Err(error);
        }

        Ok(Self {
            listener: Listener::new(id, address),
            callback_client_data,
            receiver,
        })
    }

    /// Unregisters the listener and releases all associated resources
    ///
    /// Equivalent to dropping `self`; provided for explicit, readable teardown
    pub fn remove(self) {
        drop(self);
    }

    /// Returns `Some(())` if the property has changed since the last call, or
    /// `None` if it hasn't
    ///
    /// Does not block
    /// Several changes are reported as one
    /// Use [`changes_since_last_check`](Self::changes_since_last_check) to
    /// count them
    pub fn latest(&self) -> Option<()> {
        self.receiver.try_iter().last()
    }

    /// Returns how many times the property has changed since the last call
    ///
    /// Does not block
    /// Returns `0` if no changes have occurred
    pub fn changes_since_last_check(&self) -> usize {
        self.receiver.try_iter().count()
    }

    /// Blocks the calling thread until the property changes
    ///
    /// Returns immediately if a change is already waiting
    ///
    /// Returns [`ErrorKind::ListenerHangUp`] if the internal channel is closed
    pub fn block_until_change(&self) -> Result<(), CoreAudioError> {
        match self.receiver.recv() {
            Ok(value) => Ok(value),
            Err(_) => Err(CoreAudioError::from_error_kind(ErrorKind::ListenerHangUp)),
        }
    }

    /// Blocks until a property change arrives or `duration` elapses
    ///
    /// Returns [`ErrorKind::ListenerTimeout`] on timeout and
    /// [`ErrorKind::ListenerHangUp`] if the internal channel is closed
    pub fn block_for_duration(&self, duration: Duration) -> Result<(), CoreAudioError> {
        match self.receiver.recv_timeout(duration) {
            Ok(value) => Ok(value),
            Err(error) => match error {
                RecvTimeoutError::Timeout => {
                    Err(CoreAudioError::from_error_kind(ErrorKind::ListenerTimeout))
                }
                RecvTimeoutError::Disconnected => {
                    Err(CoreAudioError::from_error_kind(ErrorKind::ListenerHangUp))
                }
            },
        }
    }
}

/// Data shared between a [`CallbackListener`] and its C callback
struct SinkCallbackData<T> {
    /// The size of the data
    size: PropertySize,
    /// Function that deserialises raw bytes into a value of type `T`
    read: fn(&[u8]) -> Result<T, CoreAudioError>,
    /// Called with every new value, or the error reading it
    sink: Box<dyn Fn(Result<T, CoreAudioError>) + Send + Sync>,
}

/// Watches a CoreAudio property and calls a closure on every change
///
/// The closure runs on CoreAudio's notification thread, once per change, in
/// the order CoreAudio reports them
/// It gets the property's new value, or the error reading it, so a failing
/// property is seen rather than silently skipped
/// Keep it short: hand the value on to wherever the work happens
///
/// Unlike [`PropertyListener`] this holds no channel, so nothing has to block
/// a thread waiting for changes, and it can be moved between threads
///
/// Obtain a `CallbackListener` by calling `add_listener_with` on an
/// [`AudioObject`](crate::AudioObject)
/// Dropping it removes the listener
pub struct CallbackListener<T, D, A> {
    /// The listener information
    listener: Listener<D, A>,
    /// Shared callback context; kept alive for the duration of the listener
    callback_client_data: *mut SinkCallbackData<T>,
}

// The raw pointer is owned by the listener and only freed on drop, and the
// sink it points to is `Send + Sync`
unsafe impl<T, D, A> Send for CallbackListener<T, D, A> {}
unsafe impl<T, D, A> Sync for CallbackListener<T, D, A> {}

impl<T, D, A> Drop for CallbackListener<T, D, A> {
    fn drop(&mut self) {
        unsafe {
            AudioObjectRemovePropertyListener(
                self.listener.id,
                NonNull::from(&self.listener.address),
                Some(sink_callback::<T, D, A>),
                self.callback_client_data as *mut c_void,
            );
            drop(Box::from_raw(self.callback_client_data));
        }
    }
}

impl<T, D, A> CallbackListener<T, D, A> {
    /// Registers a property listener on the object identified by `id` that
    /// calls `sink` on every change
    pub(crate) fn try_new<S>(
        id: AudioObjectID,
        size: PropertySize,
        address: AudioObjectPropertyAddress,
        read: fn(&[u8]) -> Result<T, CoreAudioError>,
        sink: S,
    ) -> Result<Self, CoreAudioError>
    where
        S: Fn(Result<T, CoreAudioError>) + Send + Sync + 'static,
    {
        let callback_client_data = Box::into_raw(Box::new(SinkCallbackData {
            size,
            read,
            sink: Box::new(sink),
        }));

        let status = unsafe {
            AudioObjectAddPropertyListener(
                id,
                NonNull::from(&address),
                Some(sink_callback::<T, D, A>),
                callback_client_data as *mut c_void,
            )
            .check()
        };

        if let Err(error) = status {
            // Never registered, so nothing else holds the pointer
            drop(unsafe { Box::from_raw(callback_client_data) });
            return Err(error);
        }

        Ok(Self {
            listener: Listener::new(id, address),
            callback_client_data,
        })
    }

    /// Unregisters the listener and releases all associated resources
    ///
    /// Equivalent to dropping `self`; provided for explicit, readable teardown
    pub fn remove(self) {
        drop(self);
    }
}

/// Watches a custom property and calls a closure on every change
///
/// Works like a [`CallbackListener`], with each new value decoded the way
/// [`get_custom`](crate::AudioObject::get_custom) decodes it
///
/// Obtain a `CustomCallbackListener` by calling `add_custom_listener_with` on
/// an [`AudioObject`](crate::AudioObject)
/// Dropping it removes the listener
pub struct CustomCallbackListener {
    /// Reads the raw data, which the sink decodes
    listener: CallbackListener<Vec<u8>, Global, ReadWrite>,
}

impl CustomCallbackListener {
    /// Registers a listener for the custom property at `address` that decodes
    /// each new value as `data_type` and calls `sink` with it
    pub(crate) fn try_new<S>(
        id: AudioObjectID,
        address: AudioObjectPropertyAddress,
        data_type: CustomPropertyDataType,
        sink: S,
    ) -> Result<Self, CoreAudioError>
    where
        S: Fn(Result<CustomValue, CoreAudioError>) + Send + Sync + 'static,
    {
        let listener = CallbackListener::try_new(
            id,
            PropertySize::Unknown,
            address,
            read_bytes,
            move |bytes: Result<Vec<u8>, CoreAudioError>| {
                sink(bytes.and_then(|bytes| read_custom(data_type, &bytes)))
            },
        )?;

        Ok(Self { listener })
    }

    /// Unregisters the listener and releases all associated resources
    ///
    /// Equivalent to dropping `self`; provided for explicit, readable teardown
    pub fn remove(self) {
        self.listener.remove();
    }
}

// ---- Functions ------------

/// CoreAudio property listener callback
///
/// Called by CoreAudio on a private thread whenever the watched property
/// changes
/// Reads the new property value and sends it over the MPSC channel so that the
/// owning [`PropertyListener`] can deliver it to the caller
unsafe extern "C-unwind" fn io_callback<T, D, A>(
    device_id: u32,
    _queue: u32,
    address: NonNull<AudioObjectPropertyAddress>,
    client_data: *mut c_void,
) -> OSStatus {
    let client_data = unsafe { &*(client_data as *mut ClientCallbackData<T>) };

    let property: Property<T, D, A, Listenable, NoExtra> = Property::new(
        unsafe { *address.as_ptr() },
        client_data.size,
        client_data.read,
        // Never written to: the callback only reads
        |_| Qualifier::from_bytes(Vec::new()),
    );

    let data = match get_property_internal(device_id, property) {
        Ok(data) => data,
        Err(error) => return error.code(),
    };

    match client_data.sender.send(data) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// CoreAudio property listener callback for a [`StatelessPropertyListener`]
///
/// Called by CoreAudio on a private thread whenever the watched property
/// changes
/// Sends a `()` over the MPSC channel without reading the property
///
/// Not generic, so that it has a single address
/// CoreAudio needs the same address to remove the listener
unsafe extern "C-unwind" fn stateless_io_callback(
    _device_id: u32,
    _queue: u32,
    _address: NonNull<AudioObjectPropertyAddress>,
    client_data: *mut c_void,
) -> OSStatus {
    let client_data = unsafe { &*(client_data as *mut StatelessClientCallbackData) };

    match client_data.sender.send(()) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// CoreAudio property listener callback for a [`CallbackListener`]
///
/// Called by CoreAudio on a private thread whenever the watched property
/// changes
/// Reads the new value and hands it, or the error reading it, to the listener's
/// sink
unsafe extern "C-unwind" fn sink_callback<T, D, A>(
    device_id: u32,
    _queue: u32,
    address: NonNull<AudioObjectPropertyAddress>,
    client_data: *mut c_void,
) -> OSStatus {
    let client_data = unsafe { &*(client_data as *mut SinkCallbackData<T>) };

    let property: Property<T, D, A, Listenable, NoExtra> = Property::new(
        unsafe { *address.as_ptr() },
        client_data.size,
        client_data.read,
        // Never written to: the callback only reads
        |_| Qualifier::from_bytes(Vec::new()),
    );

    (client_data.sink)(get_property_internal(device_id, property));
    0
}
