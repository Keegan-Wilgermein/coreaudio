//! CoreAudio object hierarchy: system, device, and stream
//!
//! The central type is [`AudioObject<T>`], where `T` is a marker that selects
//! which methods are available
//! The markers are [`System`], [`Device`], [`Stream`], [`Process`], [`Tap`],
//! [`SubTap`], [`Plugin`], [`AudioBox`], [`Clock`], [`Control`], and [`Global`]
//! Property access, listener registration, and I/O proc creation are all gated
//! through the type system so invalid operations are rejected at compile time

#![allow(unsafe_code)]

// ---- Imports ------------
use crate::{
    data_types::{CustomPropertyDataType, CustomPropertyInfo, CustomValue, PropertySize, Scope},
    encode::{encode_bytes, encode_custom},
    errors::{CoreAudioError, ErrorKind, OSStatusCheck},
    io_proc::{AudioBuffer, IOProc},
    listener::{
        CallbackListener, CustomCallbackListener, PropertyListener, StatelessPropertyListener,
    },
    property::{
        BOX_CLOCK_DEVICE_LIST, BOX_DEVICE_LIST, CLOCK_CONTROL_LIST, DEVICE_CONTROL_LIST,
        DEVICE_INPUT_STREAMS, DEVICE_OUTPUT_STREAMS, NoExtra, PLUGIN_BOX_LIST,
        PLUGIN_CLOCK_DEVICE_LIST, PLUGIN_DEVICE_LIST, Property, ReadWrite, SYSTEM_BOX_LIST,
        SYSTEM_CLOCK_DEVICE_LIST, SYSTEM_DEFAULT_INPUT, SYSTEM_DEFAULT_OUTPUT, SYSTEM_DEVICES,
        SYSTEM_PLUGIN_LIST, SYSTEM_PROCESS_OBJECT_LIST, SYSTEM_TRANSPORT_MANAGER_LIST, Silent,
    },
    read::{read_bytes, read_custom},
    traits::{
        CanListen, HasAllData, IntoNonNull, Object, ObjectCompatibleWith, PtrIntoNonNull, Readable,
        Writeable,
    },
};
use objc2_core_audio::{
    AudioObjectGetPropertyData, AudioObjectGetPropertyDataSize, AudioObjectID,
    AudioObjectPropertyAddress, AudioObjectSetPropertyData, kAudioObjectSystemObject,
};
use std::{ffi::c_void, marker::PhantomData, ptr::null};

// ---- Structs ------------

/// Marker for [`AudioObject`] granting access to properties on any object type
///
/// `Global` properties are defined on the base `AudioObject` class in CoreAudio
/// and apply equally to system objects, devices, and streams
///
/// A `Property<_, Global, _, _, _>` constant can be used with any `AudioObject`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Global;

/// Marker for [`AudioObject`] granting access to system-wide HAL properties
///
/// Construct the system object with `AudioObject::<System>::default()`
///
/// It exposes device enumeration, default device selection, and global HAL
/// state
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct System;

/// Marker for [`AudioObject`] granting access to HAL plug-in properties
///
/// Transport managers are plug-ins too, and use the same marker
/// Obtain them from [`AudioObject::<System>::plugins`] or
/// [`AudioObject::<System>::transport_managers`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Plugin;

/// Marker for [`AudioObject`] granting access to audio box properties
///
/// A box is a piece of hardware that holds other devices, such as an interface
/// with several of them
/// Obtain them from [`AudioObject::<System>::boxes`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AudioBox;

/// Marker for [`AudioObject`] granting access to clock device properties
///
/// A clock device keeps time for other devices, and has no streams of its own
/// Obtain them from [`AudioObject::<System>::clocks`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Clock;

/// Marker for [`AudioObject`] granting access to control properties
///
/// A control is a single adjustable part of a device or clock: a slider, level,
/// boolean, selector or stereo pan
/// Obtain them from [`AudioObject::<Device>::controls`] or
/// [`AudioObject::<Clock>::controls`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Control;

/// Marker for properties that belong to an audio unit
///
/// An audio unit isn't an `AudioObject`, so these are used with an
/// [`AudioUnit`](crate::AudioUnit) instead
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Unit;

/// Marker for [`AudioObject`] granting access to device-specific properties
///
/// Obtain device objects from [`AudioObject::<System>::devices`] or
/// [`AudioObject::<System>::devices_with_scope`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Device;

/// Marker for [`AudioObject`] granting access to stream-specific properties
///
/// Obtain stream objects from [`AudioObject::<Device>::streams`] or
/// [`AudioObject::<Device>::streams_with_scope`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stream;

/// Marker for [`AudioObject`] granting access to process properties
///
/// Every process that has used CoreAudio has a process object (macOS 14.2+)
/// Obtain them from [`AudioObject::<System>::processes`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Process;

/// Marker for [`AudioObject`] granting access to process tap properties
///
/// A tap captures the audio a set of processes output (macOS 14.2+)
/// Create one with `ProcessTap` (the `process-tap` feature)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tap;

/// Marker for [`AudioObject`] granting access to the properties of a tap inside
/// an aggregate device
///
/// Obtain their IDs from [`AGGREGATE_SUB_TAP_LIST`](crate::AGGREGATE_SUB_TAP_LIST)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubTap;

/// A CoreAudio HAL object identified by an `AudioObjectID`
///
/// The type parameter `T` is one of [`System`], [`Device`], [`Stream`],
/// [`Process`], [`Tap`], [`SubTap`], [`Plugin`], [`AudioBox`], [`Clock`], or
/// [`Control`]
/// and determines which `impl` blocks, and therefore which methods
/// and properties, are available on this value
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AudioObject<T: Object> {
    /// Raw CoreAudio object identifier
    id: AudioObjectID,
    _marker: PhantomData<T>,
}

impl Default for AudioObject<System> {
    /// Returns the singleton system object (`kAudioObjectSystemObject`)
    fn default() -> Self {
        Self {
            id: kAudioObjectSystemObject as u32,
            _marker: PhantomData,
        }
    }
}

impl<C: Object> From<u32> for AudioObject<C> {
    fn from(value: u32) -> Self {
        Self {
            id: value,
            _marker: PhantomData,
        }
    }
}

impl<C: Object> AudioObject<C> {
    /// Returns the raw `AudioObjectID` for this object
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Reads a property value scoped to `C` compatible AudioObjects
    ///
    /// The property constant must be [`ReadOnly`](crate::property::ReadOnly) or
    /// [`ReadWrite`]
    pub fn get_property<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
    ) -> Result<V, CoreAudioError>
    where
        D: ObjectCompatibleWith<C>,
        A: Readable,
        E: HasAllData,
    {
        get_property_internal(self.id, property)
    }

    /// Reads a translation property, whose data starts as `value` and comes
    /// back converted in place
    ///
    /// For properties like `DEVICE_OUTPUT_VOLUME_DECIBELS_TO_SCALAR`, where
    /// CoreAudio reads its input from the data buffer itself
    pub fn translate<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
        value: V,
    ) -> Result<V, CoreAudioError>
    where
        D: ObjectCompatibleWith<C>,
        E: HasAllData,
    {
        let buffer = (property.encode)(value).bytes;
        read_property_internal(self.id, property, buffer)
    }

    /// Returns the size in bytes of a property's data
    ///
    /// Uses the size recorded on the property when it is known, and otherwise
    /// asks CoreAudio
    pub fn get_property_data_size<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
    ) -> Result<u32, CoreAudioError>
    where
        D: ObjectCompatibleWith<C>,
        E: HasAllData,
    {
        get_property_data_size_internal(self.id, &property)
    }

    /// Reads a custom property, one a HAL plug-in added to this object
    ///
    /// `info` comes from [`OBJECT_CUSTOM_PROPERTY_INFO_LIST`](crate::OBJECT_CUSTOM_PROPERTY_INFO_LIST)
    /// It doesn't say which scope or element the property is on; most are on
    /// [`Scope::Global`] and element `0`
    ///
    /// The value is decoded by the data type the property declares: a
    /// [`CustomValue::String`] for a `CFString`, a
    /// [`CustomValue::PropertyList`] for a `CFPropertyList`, and the bytes as
    /// they are in a [`CustomValue::Raw`] for anything else
    ///
    /// Returns [`ErrorKind::BadCustomData`] if `qualifier` doesn't fit the
    /// qualifier type the property declares, or CoreAudio returns data that
    /// doesn't fit its value type
    pub fn get_custom(
        &self,
        info: CustomPropertyInfo,
        scope: Scope,
        element: u32,
        qualifier: Option<CustomValue>,
    ) -> Result<CustomValue, CoreAudioError> {
        let property = custom_property(info, scope, element, qualifier)?;
        let bytes = get_property_internal(self.id, property)?;
        read_custom(info.property_data_type(), &bytes)
    }

    /// Writes a custom property, one a HAL plug-in added to this object
    ///
    /// See [`get_custom`](Self::get_custom) for the arguments
    /// `value` has to fit the data type the property declares, the same way
    /// [`get_custom`](Self::get_custom) decodes it
    /// A `CFPropertyList` property also takes a [`CustomValue::String`]
    ///
    /// Returns [`ErrorKind::BadCustomData`] if `value` or `qualifier` don't
    /// fit the property's declared types
    pub fn set_custom(
        &self,
        info: CustomPropertyInfo,
        scope: Scope,
        element: u32,
        qualifier: Option<CustomValue>,
        value: CustomValue,
    ) -> Result<(), CoreAudioError> {
        let property = custom_property(info, scope, element, qualifier)?;

        // Kept alive until the write has returned, since the bytes may point
        // into it
        let value = encode_custom(info.property_data_type(), value)?;

        set_property_internal(self.id, property, value.bytes.clone())
    }

    /// Returns the size in bytes of a custom property's data
    ///
    /// A CoreFoundation value is a reference, so its size is that of a pointer
    /// See [`get_custom`](Self::get_custom) for the arguments
    pub fn get_custom_data_size(
        &self,
        info: CustomPropertyInfo,
        scope: Scope,
        element: u32,
        qualifier: Option<CustomValue>,
    ) -> Result<u32, CoreAudioError> {
        let property = custom_property(info, scope, element, qualifier)?;
        get_property_data_size_internal(self.id, &property)
    }

    /// Registers a listener for a custom property that calls `sink` on every
    /// change
    ///
    /// See [`get_custom`](Self::get_custom) for the arguments and how each new
    /// value is decoded, and [`add_listener_with`](Self::add_listener_with) for
    /// how `sink` is called
    /// A driver doesn't have to send notifications for its custom properties,
    /// so the listener may never fire
    ///
    /// The listener reads each new value without a qualifier, so a property
    /// that declares a `CFString` or `CFPropertyList` qualifier returns
    /// [`ErrorKind::BadCustomData`]
    ///
    /// Drop the returned [`CustomCallbackListener`] to unregister
    pub fn add_custom_listener_with<S>(
        &self,
        info: CustomPropertyInfo,
        scope: Scope,
        element: u32,
        sink: S,
    ) -> Result<CustomCallbackListener, CoreAudioError>
    where
        S: Fn(Result<CustomValue, CoreAudioError>) + Send + Sync + 'static,
    {
        let property = custom_property(info, scope, element, None)?;
        CustomCallbackListener::try_new(self.id, property.address, info.property_data_type(), sink)
    }

    /// Reads a custom property whose data starts as `value` and comes back
    /// converted in place, like [`translate`](Self::translate)
    ///
    /// `value` is encoded as in [`set_custom`](Self::set_custom), and the
    /// result decoded as in [`get_custom`](Self::get_custom)
    pub fn translate_custom(
        &self,
        info: CustomPropertyInfo,
        scope: Scope,
        element: u32,
        qualifier: Option<CustomValue>,
        value: CustomValue,
    ) -> Result<CustomValue, CoreAudioError> {
        let property = custom_property(info, scope, element, qualifier)?;

        // Kept alive until the read has returned, since the bytes may point
        // into it
        let value = encode_custom(info.property_data_type(), value)?;

        let bytes = read_property_internal(self.id, property, value.bytes.clone())?;
        read_custom(info.property_data_type(), &bytes)
    }

    /// Writes a property value scoped to `C` compatible AudioObjects
    ///
    /// The property constant must be [`ReadWrite`] or
    /// [`WriteOnly`](crate::property::WriteOnly)
    pub fn set_property<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
        value: V,
    ) -> Result<(), CoreAudioError>
    where
        D: ObjectCompatibleWith<C>,
        A: Writeable,
        E: HasAllData,
    {
        set_property_internal(self.id, property, value)
    }

    /// Registers a listener for a property scoped to `C` compatible AudioObjects
    ///
    /// The property constant must be
    /// [`Listenable`](crate::property::Listenable), and can't be
    /// [`WriteOnly`](crate::property::WriteOnly): use
    /// [`add_stateless_listener`](Self::add_stateless_listener) for those
    ///
    /// Drop the returned [`PropertyListener`] to
    /// unregister
    pub fn add_listener<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
    ) -> Result<PropertyListener<V, D, A>, CoreAudioError>
    where
        V: Send + 'static,
        D: ObjectCompatibleWith<C>,
        A: Readable,
        L: CanListen,
        E: HasAllData,
    {
        PropertyListener::try_new(self.id, property.size, property.address, property.read)
    }

    /// Registers a listener that only reports that a property changed
    ///
    /// Works like [`add_listener`](Self::add_listener), but it never reads the
    /// new value, so it also works on
    /// [`WriteOnly`](crate::property::WriteOnly) properties
    ///
    /// This is useful for cases where you need to know something changed,
    /// don't care what it changed to, and don't want the overhead of another
    /// call to CoreAudio on every change
    ///
    /// Drop the returned [`StatelessPropertyListener`] to unregister
    pub fn add_stateless_listener<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
    ) -> Result<StatelessPropertyListener<D, A>, CoreAudioError>
    where
        D: ObjectCompatibleWith<C>,
        L: CanListen,
        E: HasAllData,
    {
        StatelessPropertyListener::try_new(self.id, property.address)
    }

    /// Registers a listener for a property scoped to `C` compatible AudioObjects
    ///
    /// Unlike a normal listener, it calls `sink` on each change
    ///
    /// `sink` runs on CoreAudio's notification thread with the new value, or
    /// the error reading it
    /// The same property rules apply as for
    /// [`add_listener`](Self::add_listener)
    ///
    /// Drop the returned [`CallbackListener`] to unregister
    pub fn add_listener_with<V, D, A, L, E, S>(
        &self,
        property: Property<V, D, A, L, E>,
        sink: S,
    ) -> Result<CallbackListener<V, D, A>, CoreAudioError>
    where
        V: 'static,
        D: ObjectCompatibleWith<C>,
        A: Readable,
        L: CanListen,
        E: HasAllData,
        S: Fn(Result<V, CoreAudioError>) + Send + Sync + 'static,
    {
        CallbackListener::try_new(
            self.id,
            property.size,
            property.address,
            property.read,
            sink,
        )
    }

    /// Forcefully sets the property's value
    ///
    /// Use this if you have to interact with a
    /// device that doesn't follow the normal conventions
    ///
    /// # Safety
    /// Unlike the normal property setter, this version
    /// will ignore whether the property is
    /// - Writable
    /// - Has an element
    /// - Has qualifier data
    /// - Is being called on the correct kind of device
    ///
    /// This leaves it up to the caller to confirm all of these
    ///
    /// The function will still return a `CoreAudioError` if it
    /// fails for any reason instead of crashing,
    /// but it will not be able to say why
    pub unsafe fn force_set_property<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
        value: V,
    ) -> Result<(), CoreAudioError> {
        set_property_internal(self.id, property, value)
    }

    /// Forcefully registers a stateless listener for a property
    ///
    /// Use this if you have to interact with a
    /// device that doesn't follow the normal conventions
    ///
    /// # Safety
    /// Unlike the normal listener, this version
    /// will ignore whether the property is
    /// - [`Listenable`](crate::property::Listenable)
    /// - Has an element
    /// - Has qualifier data
    /// - Is being called on the correct kind of device
    ///
    /// CoreAudio accepts a listener on any property, so this
    /// can't misbehave, but it may never fire
    /// It's up to the caller to know the property really does notify
    ///
    /// Unlike [`force_add_listener`](Self::force_add_listener), it never reads
    /// the property, so it also works on properties that need a qualifier
    ///
    /// Drop the returned [`StatelessPropertyListener`] to unregister
    pub unsafe fn force_add_stateless_listener<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
    ) -> Result<StatelessPropertyListener<D, A>, CoreAudioError> {
        StatelessPropertyListener::try_new(self.id, property.address)
    }

    /// Forcefully registers a listener for a property
    ///
    /// Use this if you have to interact with a
    /// device that doesn't follow the normal conventions
    ///
    /// # Safety
    /// Unlike the normal listener, this version
    /// will ignore whether the property is
    /// - [`Listenable`](crate::property::Listenable)
    /// - Has an element
    /// - Is being called on the correct kind of device
    ///
    /// CoreAudio accepts a listener on any property, so this
    /// can't misbehave, but it may never fire
    /// It's up to the caller to know the property really does notify
    ///
    /// The listener reads the property with no qualifier data, so
    /// properties that need a qualifier will fail to read
    /// Use [`force_add_listener_with`](Self::force_add_listener_with) to see
    /// those errors
    ///
    /// Drop the returned [`PropertyListener`] to unregister
    pub unsafe fn force_add_listener<V, D, A, L, E>(
        &self,
        property: Property<V, D, A, L, E>,
    ) -> Result<PropertyListener<V, D, A>, CoreAudioError>
    where
        V: Send + 'static,
    {
        PropertyListener::try_new(self.id, property.size, property.address, property.read)
    }

    /// Forcefully registers a listener for a property that calls `sink` on each change
    ///
    /// # Safety
    /// The same rules are ignored as for
    /// [`force_add_listener`](Self::force_add_listener)
    ///
    /// Drop the returned [`CallbackListener`] to unregister
    pub unsafe fn force_add_listener_with<V, D, A, L, E, S>(
        &self,
        property: Property<V, D, A, L, E>,
        sink: S,
    ) -> Result<CallbackListener<V, D, A>, CoreAudioError>
    where
        V: 'static,
        S: Fn(Result<V, CoreAudioError>) + Send + Sync + 'static,
    {
        CallbackListener::try_new(
            self.id,
            property.size,
            property.address,
            property.read,
            sink,
        )
    }
}

// ---- Implementation on `AudioObject<System>` --------------------------
impl AudioObject<System> {
    /// Returns all audio devices currently known to the HAL, regardless of scope
    pub fn devices(&self) -> Result<Vec<AudioObject<Device>>, CoreAudioError> {
        Ok(get_property_internal(self.id, SYSTEM_DEVICES)?
            .iter()
            .map(|id| AudioObject::<Device>::from(*id))
            .collect())
    }

    /// Returns all audio devices that have at least one stream in the given scope
    ///
    /// Devices with no streams in `scope` (e.g. an output-only device queried
    /// with `Scope::Input`) are excluded from the result
    pub fn devices_with_scope(
        &self,
        scope: Scope,
    ) -> Result<Vec<AudioObject<Device>>, CoreAudioError> {
        // Streams only go in or out
        if !matches!(scope, Scope::Input | Scope::Output) {
            return Err(CoreAudioError::from_error_kind(ErrorKind::BadScope));
        }

        Ok(self
            .devices()?
            .into_iter()
            .filter(|device| {
                device
                    .streams_with_scope(scope)
                    .is_ok_and(|streams| !streams.is_empty())
            })
            .collect())
    }

    /// Returns every process object the HAL knows: each process that has used
    /// CoreAudio (macOS 14.2+)
    /// Listen to [`crate::SYSTEM_PROCESS_OBJECT_LIST`] to hear processes come
    /// and go
    pub fn processes(&self) -> Result<Vec<AudioObject<Process>>, CoreAudioError> {
        Ok(get_property_internal(self.id, SYSTEM_PROCESS_OBJECT_LIST)?
            .iter()
            .map(|id| AudioObject::<Process>::from(*id))
            .collect())
    }

    /// Returns every audio box the HAL knows
    ///
    /// The devices in a box only appear once it's acquired: see
    /// [`BOX_ACQUIRED`](crate::BOX_ACQUIRED)
    pub fn boxes(&self) -> Result<Vec<AudioObject<AudioBox>>, CoreAudioError> {
        self.get_property(SYSTEM_BOX_LIST).map(objects)
    }

    /// Returns every clock device the HAL knows
    pub fn clocks(&self) -> Result<Vec<AudioObject<Clock>>, CoreAudioError> {
        self.get_property(SYSTEM_CLOCK_DEVICE_LIST).map(objects)
    }

    /// Returns every plug-in the HAL has loaded
    pub fn plugins(&self) -> Result<Vec<AudioObject<Plugin>>, CoreAudioError> {
        self.get_property(SYSTEM_PLUGIN_LIST).map(objects)
    }

    /// Returns the plug-ins that are transport managers, which make end point
    /// devices
    pub fn transport_managers(&self) -> Result<Vec<AudioObject<Plugin>>, CoreAudioError> {
        self.get_property(SYSTEM_TRANSPORT_MANAGER_LIST)
            .map(objects)
    }

    /// Returns the device currently selected as the system default for `scope`
    pub fn current_device(&self, scope: Scope) -> Result<AudioObject<Device>, CoreAudioError> {
        let id = match scope {
            Scope::Input => self.get_property(SYSTEM_DEFAULT_INPUT)?,
            Scope::Output => self.get_property(SYSTEM_DEFAULT_OUTPUT)?,
            Scope::Global | Scope::PlayThrough => {
                return Err(CoreAudioError::from_error_kind(ErrorKind::BadScope));
            }
        };

        Ok(AudioObject::<Device>::from(id))
    }
}

// ---- Implementation on `AudioObject<Device>` --------------------------
impl AudioObject<Device> {
    /// Returns all streams on this device, regardless of scope
    ///
    /// Input and output streams are combined into a single list
    pub fn streams(&self) -> Result<Vec<AudioObject<Stream>>, CoreAudioError> {
        let mut streams = self.get_property(DEVICE_INPUT_STREAMS)?;
        let output_streams = self.get_property(DEVICE_OUTPUT_STREAMS)?;
        output_streams.iter().for_each(|stream| {
            streams.push(*stream);
        });

        Ok(streams
            .iter()
            .map(|stream| AudioObject::<Stream>::from(*stream))
            .collect())
    }

    /// Returns all streams on this device in the given scope
    pub fn streams_with_scope(
        &self,
        scope: Scope,
    ) -> Result<Vec<AudioObject<Stream>>, CoreAudioError> {
        let streams = match scope {
            Scope::Input => self.get_property(DEVICE_INPUT_STREAMS)?,
            Scope::Output => self.get_property(DEVICE_OUTPUT_STREAMS)?,
            Scope::Global | Scope::PlayThrough => {
                return Err(CoreAudioError::from_error_kind(ErrorKind::BadScope));
            }
        };

        Ok(streams
            .iter()
            .map(|stream| AudioObject::<Stream>::from(*stream))
            .collect())
    }

    /// Returns every control on this device, such as its volumes and mutes
    ///
    /// [`CONTROL_SCOPE`](crate::CONTROL_SCOPE) and
    /// [`CONTROL_ELEMENT`](crate::CONTROL_ELEMENT) say which part of the device
    /// a control belongs to
    pub fn controls(&self) -> Result<Vec<AudioObject<Control>>, CoreAudioError> {
        self.get_property(DEVICE_CONTROL_LIST).map(objects)
    }

    /// Registers an audio render callback on this device and returns the
    /// resulting [`IOProc`]
    ///
    /// The callback receives a slice of [`AudioBuffer`]s once per I/O cycle
    /// Call [`IOProc::play`] to start audio delivery
    pub fn add_io_proc<F>(&self, scope: Scope, callback: F) -> Result<IOProc, CoreAudioError>
    where
        F: FnMut(&mut [AudioBuffer]) + Send + 'static,
    {
        // An IO proc reads or writes one side of the device
        if !matches!(scope, Scope::Input | Scope::Output) {
            return Err(CoreAudioError::from_error_kind(ErrorKind::BadScope));
        }

        IOProc::try_new(self, scope, callback)
    }
}

// ---- Implementation on `AudioObject<Clock>` --------------------------
impl AudioObject<Clock> {
    /// Returns every control on this clock device
    pub fn controls(&self) -> Result<Vec<AudioObject<Control>>, CoreAudioError> {
        self.get_property(CLOCK_CONTROL_LIST).map(objects)
    }
}

// ---- Implementation on `AudioObject<AudioBox>` --------------------------
impl AudioObject<AudioBox> {
    /// Returns the devices that came from this box
    pub fn devices(&self) -> Result<Vec<AudioObject<Device>>, CoreAudioError> {
        self.get_property(BOX_DEVICE_LIST).map(objects)
    }

    /// Returns the clock devices that came from this box
    pub fn clocks(&self) -> Result<Vec<AudioObject<Clock>>, CoreAudioError> {
        self.get_property(BOX_CLOCK_DEVICE_LIST).map(objects)
    }
}

// ---- Implementation on `AudioObject<Plugin>` --------------------------
impl AudioObject<Plugin> {
    /// Returns the devices this plug-in provides
    pub fn devices(&self) -> Result<Vec<AudioObject<Device>>, CoreAudioError> {
        self.get_property(PLUGIN_DEVICE_LIST).map(objects)
    }

    /// Returns the boxes this plug-in provides
    pub fn boxes(&self) -> Result<Vec<AudioObject<AudioBox>>, CoreAudioError> {
        self.get_property(PLUGIN_BOX_LIST).map(objects)
    }

    /// Returns the clock devices this plug-in provides
    pub fn clocks(&self) -> Result<Vec<AudioObject<Clock>>, CoreAudioError> {
        self.get_property(PLUGIN_CLOCK_DEVICE_LIST).map(objects)
    }
}

// ---- Implementation on `AudioObject<Stream>` --------------------------
impl AudioObject<Stream> {}

// ---- Implementation on `AudioObject<Process>` --------------------------
impl AudioObject<Process> {}

// ---- Implementation on `AudioObject<Tap>` --------------------------
impl AudioObject<Tap> {}

// ---- Functions -----------

/// Wraps the IDs CoreAudio returned as objects of one kind
fn objects<C: Object>(ids: Vec<AudioObjectID>) -> Vec<AudioObject<C>> {
    ids.into_iter().map(AudioObject::from).collect()
}

/// Reads a property from the object identified by `id`
///
/// Calls `AudioObjectGetPropertyDataSize` to determine the required buffer
/// size, allocates the buffer, then calls `AudioObjectGetPropertyData` and
/// deserialises the result using `property.read`
pub(crate) fn get_property_internal<V, D, A, L, E>(
    id: AudioObjectID,
    property: Property<V, D, A, L, E>,
) -> Result<V, CoreAudioError> {
    let size = get_property_data_size_internal(id, &property)?;
    read_property_internal(id, property, vec![0u8; size as usize])
}

/// Reads a property into `buffer`, which CoreAudio sees as the data's
/// starting value, then deserialises it using `property.read`
fn read_property_internal<V, D, A, L, E>(
    id: AudioObjectID,
    mut property: Property<V, D, A, L, E>,
    mut buffer: Vec<u8>,
) -> Result<V, CoreAudioError> {
    let (q_len, q_data) = get_q_data_len(&property);
    let mut size = buffer.len() as u32;

    unsafe {
        AudioObjectGetPropertyData(
            id,
            property.address.non_null(),
            q_len,
            q_data,
            size.non_null(),
            buffer.as_mut_ptr().cast::<c_void>().non_null(),
        )
        .check()?;

        // CoreAudio may have written less than the buffer holds
        buffer.truncate(size as usize);
        (property.read)(&buffer)
    }
}

/// Writes a property value to the object identified by `id`
///
/// Calls `property.encode` to serialise `value` to bytes, then passes those
/// bytes to `AudioObjectSetPropertyData`
/// Ignores the access marker: CoreAudio decides whether the write is allowed
pub(crate) fn set_property_internal<V, D, A, L, E>(
    id: AudioObjectID,
    mut property: Property<V, D, A, L, E>,
    value: V,
) -> Result<(), CoreAudioError> {
    unsafe {
        let out_data = (property.encode)(value);

        let (q_len, q_data) = get_q_data_len(&property);

        let size = out_data.bytes.len() as u32;
        AudioObjectSetPropertyData(
            id,
            property.address.non_null(),
            q_len,
            q_data,
            size,
            (out_data.bytes.as_ptr() as *const c_void).non_null(),
        )
        .check()?;

        Ok(())
    }
}

/// Gets the q_len and q_data as a tuple
/// of ( q_len, q_data )
fn get_q_data_len<V, D, A, L, E>(property: &Property<V, D, A, L, E>) -> (u32, *const c_void) {
    property.qualifier.as_ref().map_or((0, null()), |q| {
        (q.bytes.len() as u32, q.bytes.as_ptr() as *const c_void)
    })
}

/// Gets the size of the property data for a device
fn get_property_data_size_internal<V, D, A, L, E>(
    id: AudioObjectID,
    property: &Property<V, D, A, L, E>,
) -> Result<u32, CoreAudioError> {
    let (q_len, q_data) = get_q_data_len(property);

    match property.size {
        PropertySize::Known(size) => Ok(size),
        PropertySize::Unknown => unsafe {
            let mut address = property.address;
            let mut size = 0u32;
            AudioObjectGetPropertyDataSize(id, address.non_null(), q_len, q_data, size.non_null())
                .check()?;

            Ok(size)
        },
    }
}

/// A property for a custom selector, reading and writing raw bytes
///
/// Returns [`ErrorKind::BadCustomData`] if `qualifier` doesn't fit the
/// qualifier type the property declares, or is missing where it declares a
/// CoreFoundation one
fn custom_property(
    info: CustomPropertyInfo,
    scope: Scope,
    element: u32,
    qualifier: Option<CustomValue>,
) -> Result<Property<Vec<u8>, Global, ReadWrite, Silent, NoExtra>, CoreAudioError> {
    let mut property = Property::new(
        AudioObjectPropertyAddress {
            mSelector: info.selector(),
            mScope: scope.property_scope(),
            mElement: element,
        },
        PropertySize::Unknown,
        read_bytes,
        encode_bytes,
    );

    property.qualifier = qualifier
        .map(|qualifier| encode_custom(info.qualifier_data_type(), qualifier))
        .transpose()?;

    // CoreAudio would follow a missing CoreFoundation qualifier as a reference
    let needs_object = matches!(
        info.qualifier_data_type(),
        CustomPropertyDataType::CFString | CustomPropertyDataType::CFPropertyList
    );
    if needs_object && property.qualifier.is_none() {
        return Err(CoreAudioError::from_error_kind(ErrorKind::BadCustomData));
    }

    Ok(property)
}
