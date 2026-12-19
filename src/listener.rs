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
    Global,
    data_types::{CustomPropertyDataType, CustomValue, PropertySize},
    errors::{CoreAudioError, ErrorKind, OSStatusCheck},
    object::get_property_internal,
    property::{NoExtra, Property, Qualifier, ReadWrite, Silent},
    read::read_custom,
};
#[cfg(feature = "audio-units")]
use crate::{
    audio_unit::{AudioUnit, Finished, UnitInstance, read_unit_property},
    property::KeepAlive,
};
#[cfg(feature = "audio-units")]
use objc2_audio_toolbox::{
    AudioComponentInstance, AudioUnitAddPropertyListener,
    AudioUnitRemovePropertyListenerWithUserData,
};
use objc2_core_audio::{
    AudioObjectAddPropertyListener, AudioObjectID, AudioObjectPropertyAddress,
    AudioObjectRemovePropertyListener,
};
use std::ptr::NonNull;
#[cfg(feature = "audio-units")]
use std::sync::Weak;
use std::{
    ffi::c_void,
    marker::PhantomData,
    sync::{
        Arc,
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    time::Duration,
};

// ---- Registration ------------

/// What a listener is registered on
pub(crate) enum Target {
    Object(AudioObjectID),
    #[cfg(feature = "audio-units")]
    Unit(Arc<UnitInstance>),
}

impl From<AudioObjectID> for Target {
    fn from(value: AudioObjectID) -> Self {
        Self::Object(value)
    }
}

#[cfg(feature = "audio-units")]
impl From<&AudioUnit> for Target {
    fn from(value: &AudioUnit) -> Self {
        Self::Unit(value.instance().clone())
    }
}

/// The property that changed, as a callback sees it
#[derive(Clone, Copy)]
struct Change {
    source: Source,
    address: AudioObjectPropertyAddress,
}

/// What the property that changed belongs to
#[derive(Clone, Copy)]
enum Source {
    Object(AudioObjectID),
    #[cfg(feature = "audio-units")]
    Unit(AudioComponentInstance),
}

impl Change {
    /// Reads the property's new value
    fn read<T>(self, reader: &Reader<T>) -> Result<T, CoreAudioError> {
        match self.source {
            Source::Object(id) => {
                let mut property: Property<T, Global, ReadWrite, Silent, NoExtra> =
                    Property::new(self.address, reader.size, reader.read, |_| {
                        // Never written to: the callback only reads
                        Qualifier::from_bytes(Vec::new())
                    });
                property.qualifier = reader.qualifier.clone();
                get_property_internal(id, property)
            }
            // Units have no qualifiers
            #[cfg(feature = "audio-units")]
            Source::Unit(unit) => read_unit_property(unit, self.address, reader.size, reader.read),
        }
    }
}

/// How to read the new value of a property, apart from its address
struct Reader<T> {
    size: PropertySize,
    read: fn(&[u8]) -> Result<T, CoreAudioError>,
    qualifier: Option<Qualifier>,
}

impl<T> Reader<T> {
    fn new<D, A, L, E>(property: Property<T, D, A, L, E>) -> Self {
        Self {
            size: property.size,
            read: property.read,
            qualifier: property.qualifier,
        }
    }
}

/// Called on every change, on whichever thread CoreAudio reports it
type Notify = Box<dyn Fn(Change) + Send + Sync>;

/// A listener registered with CoreAudio, which unregisters when dropped
enum Registration {
    Object {
        id: AudioObjectID,
        address: AudioObjectPropertyAddress,
        /// What the C callback gets a pointer to
        notify: Arc<Notify>,
    },
    #[cfg(feature = "audio-units")]
    Unit {
        /// Weak, so that a listener doesn't keep a unit running
        unit: Weak<UnitInstance>,
        notify: Arc<UnitNotify>,
    },
}

#[cfg(feature = "audio-units")]
/// What a unit's C callback gets a pointer to
///
/// The unit keeps it, because a callback may be running on another thread as
/// the listener is removed
struct UnitNotify {
    address: AudioObjectPropertyAddress,
    notify: Notify,
    removed: Finished,
}

#[cfg(feature = "audio-units")]
impl KeepAlive for UnitNotify {
    fn finished(&self) -> bool {
        self.removed.is_past()
    }
}

impl Registration {
    fn try_new(
        target: Target,
        address: AudioObjectPropertyAddress,
        notify: impl Fn(Change) + Send + Sync + 'static,
    ) -> Result<Self, CoreAudioError> {
        let notify: Notify = Box::new(notify);

        match target {
            Target::Object(id) => {
                let notify = Arc::new(notify);

                unsafe {
                    AudioObjectAddPropertyListener(
                        id,
                        NonNull::from(&address),
                        Some(object_callback),
                        Arc::as_ptr(&notify) as *mut c_void,
                    )
                    .check()?;
                }

                Ok(Self::Object {
                    id,
                    address,
                    notify,
                })
            }
            #[cfg(feature = "audio-units")]
            Target::Unit(unit) => {
                let notify = Arc::new(UnitNotify {
                    address,
                    notify,
                    removed: Finished::default(),
                });

                unsafe {
                    AudioUnitAddPropertyListener(
                        unit.raw(),
                        address.mSelector,
                        Some(unit_callback),
                        Arc::as_ptr(&notify) as *mut c_void,
                    )
                    .check()?;
                }

                unit.keep(Qualifier::owned_by(Vec::new(), notify.clone()));
                Ok(Self::Unit {
                    unit: Arc::downgrade(&unit),
                    notify,
                })
            }
        }
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        match self {
            Self::Object {
                id,
                address,
                notify,
            } => unsafe {
                // Waits for a callback that's running on another thread
                // One on this thread is what's removing the listener, and holds
                // on to the closure itself
                AudioObjectRemovePropertyListener(
                    *id,
                    NonNull::from(&*address),
                    Some(object_callback),
                    Arc::as_ptr(notify) as *mut c_void,
                );
            },
            #[cfg(feature = "audio-units")]
            Self::Unit { unit, notify } => {
                // A unit that's gone took its listeners with it
                if let Some(unit) = unit.upgrade() {
                    unsafe {
                        AudioUnitRemovePropertyListenerWithUserData(
                            unit.raw(),
                            notify.address.mSelector,
                            Some(unit_callback),
                            Arc::as_ptr(notify) as *mut c_void,
                        );
                    }
                }
                notify.removed.mark();
            }
        }
    }
}

// ---- Structs ------------

/// Watches a CoreAudio property for changes and delivers new values over a channel
///
/// The type parameters carry compile-time information about the property:
/// - `T` — the Rust value type of the property
/// - `D` — the object kind the property belongs to (`Device`, `Stream`, etc)
/// - `A` — the access mode (`ReadOnly` or `ReadWrite`)
///
/// Obtain a `PropertyListener` by calling `add_listener` on an
/// [`AudioObject`](crate::AudioObject) or an `AudioUnit`
pub struct PropertyListener<T, D, A> {
    /// Removes the listener when dropped
    _registration: Registration,
    /// Receiving end of the MPSC channel fed by the CoreAudio callback
    receiver: Receiver<T>,
    _property: PhantomData<fn() -> (D, A)>,
}

impl<T, D, A> PropertyListener<T, D, A> {
    /// Registers a property listener on `target`
    ///
    /// The property is read inside the CoreAudio callback each time it changes
    pub(crate) fn try_new<L, E>(
        target: impl Into<Target>,
        property: Property<T, D, A, L, E>,
    ) -> Result<Self, CoreAudioError>
    where
        T: Send + 'static,
    {
        let (sender, receiver) = mpsc::channel::<T>();
        let address = property.address;
        let reader = Reader::new(property);

        let registration = Registration::try_new(target.into(), address, move |change| {
            // The receiver only goes away along with the listener
            if let Ok(value) = change.read(&reader) {
                let _ = sender.send(value);
            }
        })?;

        Ok(Self {
            _registration: registration,
            receiver,
            _property: PhantomData,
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
/// an [`AudioObject`](crate::AudioObject) or an `AudioUnit`
/// Dropping it removes the listener
pub struct StatelessPropertyListener<D, A> {
    /// Removes the listener when dropped
    _registration: Registration,
    /// Receiving end of the MPSC channel fed by the CoreAudio callback
    receiver: Receiver<()>,
    _property: PhantomData<fn() -> (D, A)>,
}

impl<D, A> StatelessPropertyListener<D, A> {
    /// Registers a property listener on `target`
    ///
    /// Only the address is needed, because the property is never read
    pub(crate) fn try_new(
        target: impl Into<Target>,
        address: AudioObjectPropertyAddress,
    ) -> Result<Self, CoreAudioError> {
        let (sender, receiver) = mpsc::channel::<()>();

        let registration = Registration::try_new(target.into(), address, move |_| {
            // The receiver only goes away along with the listener
            let _ = sender.send(());
        })?;

        Ok(Self {
            _registration: registration,
            receiver,
            _property: PhantomData,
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

/// Marks the property a listener is for, without affecting whether the
/// listener can be moved between threads
type PropertyOf<T, D, A> = fn() -> (T, D, A);

/// Watches a CoreAudio property and calls a closure on every change
///
/// The closure runs on CoreAudio's notification thread, once per change, in
/// the order CoreAudio reports them
/// An audio unit usually runs it on the thread that made the change instead
/// It gets the property's new value, or the error reading it, so a failing
/// property is seen rather than silently skipped
/// Keep it short: hand the value on to wherever the work happens
/// It can drop its own listener, such as to only hear the first change
///
/// Unlike [`PropertyListener`] this holds no channel, so nothing has to block
/// a thread waiting for changes, and it can be moved between threads
///
/// Obtain a `CallbackListener` by calling `add_listener_with` on an
/// [`AudioObject`](crate::AudioObject) or an `AudioUnit`
/// Dropping it removes the listener
pub struct CallbackListener<T, D, A> {
    /// Removes the listener when dropped
    _registration: Registration,
    _property: PhantomData<PropertyOf<T, D, A>>,
}

impl<T, D, A> CallbackListener<T, D, A> {
    /// Registers a property listener on `target` that calls `sink` on every
    /// change
    pub(crate) fn try_new<L, E, S>(
        target: impl Into<Target>,
        property: Property<T, D, A, L, E>,
        sink: S,
    ) -> Result<Self, CoreAudioError>
    where
        T: 'static,
        S: Fn(Result<T, CoreAudioError>) + Send + Sync + 'static,
    {
        let address = property.address;
        let reader = Reader::new(property);
        let registration = Registration::try_new(target.into(), address, move |change| {
            sink(change.read(&reader))
        })?;

        Ok(Self {
            _registration: registration,
            _property: PhantomData,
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
    /// Registers a listener for a custom property that decodes each new value
    /// as `data_type` and calls `sink` with it
    pub(crate) fn try_new<L, E, S>(
        id: AudioObjectID,
        property: Property<Vec<u8>, Global, ReadWrite, L, E>,
        data_type: CustomPropertyDataType,
        sink: S,
    ) -> Result<Self, CoreAudioError>
    where
        S: Fn(Result<CustomValue, CoreAudioError>) + Send + Sync + 'static,
    {
        let listener = CallbackListener::try_new(
            id,
            property,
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

/// CoreAudio property listener callback for an object
///
/// Called by CoreAudio on a private thread whenever the watched property
/// changes
///
/// Not generic, so that it has a single address
/// CoreAudio needs the same address to remove the listener
unsafe extern "C-unwind" fn object_callback(
    id: AudioObjectID,
    _count: u32,
    address: NonNull<AudioObjectPropertyAddress>,
    client_data: *mut c_void,
) -> OSStatus {
    // Holds on to the closure, in case it removes its own listener
    let notify: Arc<Notify> = unsafe {
        let pointer = client_data as *const Notify;
        Arc::increment_strong_count(pointer);
        Arc::from_raw(pointer)
    };

    notify(Change {
        source: Source::Object(id),
        address: unsafe { *address.as_ptr() },
    });
    0
}

#[cfg(feature = "audio-units")]
/// CoreAudio property listener callback for an audio unit
///
/// Units only listen by property ID, so changes to any other scope or element
/// are left out here
unsafe extern "C-unwind" fn unit_callback(
    client_data: NonNull<c_void>,
    unit: AudioComponentInstance,
    _id: u32,
    scope: u32,
    element: u32,
) {
    // Holds on to the data, in case the listener is removed in the meantime
    let data: Arc<UnitNotify> = unsafe {
        let pointer = client_data.as_ptr() as *const UnitNotify;
        Arc::increment_strong_count(pointer);
        Arc::from_raw(pointer)
    };

    if data.address.mScope == scope && data.address.mElement == element {
        (data.notify)(Change {
            source: Source::Unit(unit),
            address: data.address,
        });
    }
}
