//! Audio Units: finding them, running them, and their properties
//!
//! [`AudioComponent::find`] lists the units installed on the system, and
//! [`AudioUnit::new`] creates one from a [`ComponentDescription`]
//!
//! An [`AudioUnit`] has the same property methods as an
//! [`AudioObject`](crate::AudioObject), for the constants made for
//! [`Unit`]: those beginning with `UNIT_`, and the ones for a kind of unit, such
//! as `OUTPUT_UNIT_` or `MIXER_UNIT_`
//! It isn't an `AudioObject` itself, because CoreAudio identifies units by a
//! pointer rather than an `AudioObjectID`
//!
//! Callbacks and buffers a unit goes on using after they're set, such as a
//! [`UnitRenderCallback`], are kept alive by the unit

#![allow(unsafe_code)]

// ---- Modules ------------
mod buffers;
mod callbacks;
pub(crate) mod encode;
pub(crate) mod read;

// ---- Re-exports ------------
pub use buffers::{AudioFile, ScheduledAudioSlice, ScheduledFileRegion, UnitExternalBuffer};
pub(crate) use buffers::{
    encode_scheduled_audio_slice, encode_scheduled_file_region, encode_unit_external_buffer,
    encode_vec_audio_file,
};
pub use callbacks::{
    HostBeat, HostMusicalTime, HostTransport, InputSamplesInOutputCallback, MIDICallbacks,
    MIDIEventListCallback, MIDIEventPacket, MIDIEvents, MIDIInputEvent, MIDIOutputCallback,
    MIDIPacket, MIDIPackets, MutedSpeechActivityListener, RemoteControlEventListener,
    RenderContextObserver, UnitFunctionPointer, UnitHostCallbacks, UnitRender, UnitRenderCallback,
    ViewControllerRequest,
};
pub(crate) use callbacks::{
    encode_input_samples_in_output_callback, encode_midi_callbacks,
    encode_midi_event_list_callback, encode_midi_output_callback,
    encode_muted_speech_activity_listener, encode_remote_control_event_listener,
    encode_unit_host_callbacks, encode_unit_render_callback, encode_view_controller_request,
};

// ---- Imports ------------
use self::read::read_stream_description_raw;
use crate::{
    buffer_list::BufferList,
    data_types::{ComponentDescription, PropertySize, Time, UnitScope},
    encode::struct_bytes,
    errors::{CoreAudioError, ErrorKind, OSStatusCheck},
    listener::{CallbackListener, PropertyListener, StatelessPropertyListener},
    object::Unit,
    property::{KeepAlive, Property, Qualifier},
    raw::{FromRaw, IntoRaw},
    read::{read_string, read_struct},
    traits::{CanListen, HasAllData, Readable, Writeable},
};
use buffers::is_deinterleaved_f32;
use objc2_audio_toolbox::{
    AudioComponent as RawComponent, AudioComponentCopyName, AudioComponentDescription,
    AudioComponentFindNext, AudioComponentGetDescription, AudioComponentGetVersion,
    AudioComponentInstance, AudioComponentInstanceDispose, AudioComponentInstanceGetComponent,
    AudioComponentInstanceNew, AudioOutputUnitStart, AudioOutputUnitStop, AudioUnitConnection,
    AudioUnitGetParameter, AudioUnitGetProperty, AudioUnitGetPropertyInfo, AudioUnitInitialize,
    AudioUnitRender, AudioUnitRenderActionFlags, AudioUnitReset, AudioUnitSetParameter,
    AudioUnitSetProperty, AudioUnitUninitialize, kAudioUnitProperty_MakeConnection,
    kAudioUnitProperty_SetRenderCallback, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Global,
    kAudioUnitScope_Output,
};
use objc2_core_audio::AudioObjectPropertyAddress;
use objc2_core_audio_types::{AudioBuffer, AudioStreamBasicDescription};
use std::{
    ffi::c_void,
    ptr::{NonNull, null, null_mut},
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

// ---- Components ------------

/// A kind of audio unit installed on the system, which instances are made from
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioComponent(NonNull<c_void>);

// Components stay registered for as long as the process runs, and can be used
// from any thread
unsafe impl Send for AudioComponent {}
unsafe impl Sync for AudioComponent {}

impl AudioComponent {
    /// Lists every component that matches `description`
    ///
    /// A type, subtype or manufacturer of `0` matches anything, so
    /// `ComponentDescription::default()` lists them all
    pub fn find(description: ComponentDescription) -> Vec<Self> {
        let mut description: AudioComponentDescription = description.into_raw();
        let mut components = Vec::new();
        let mut last: RawComponent = null_mut();

        loop {
            last = unsafe { AudioComponentFindNext(last, NonNull::from(&mut description)) };
            match NonNull::new(last) {
                Some(component) => components.push(Self(component.cast())),
                None => return components,
            }
        }
    }

    /// The component's name, usually the manufacturer and then the unit, such
    /// as `Apple: AUDelay`
    pub fn name(&self) -> Result<String, CoreAudioError> {
        let mut name = null();
        unsafe { AudioComponentCopyName(self.raw(), NonNull::from(&mut name)).check()? };
        read_string(&(name as usize).to_ne_bytes())
    }

    /// The component's exact type, subtype and manufacturer
    pub fn description(&self) -> Result<ComponentDescription, CoreAudioError> {
        let mut description: AudioComponentDescription = ComponentDescription::default().into_raw();
        unsafe {
            AudioComponentGetDescription(self.raw(), NonNull::from(&mut description)).check()?
        };
        Ok(ComponentDescription::from_raw(description))
    }

    /// The component's version, with the major, minor and bug fix versions in
    /// the top two, next and lowest bytes
    ///
    /// Version 1.2.3 is `0x00010203`
    pub fn version(&self) -> Result<u32, CoreAudioError> {
        let mut version = 0;
        unsafe { AudioComponentGetVersion(self.raw(), NonNull::from(&mut version)).check()? };
        Ok(version)
    }

    /// Creates an instance of the component
    pub fn new_unit(&self) -> Result<AudioUnit, CoreAudioError> {
        let mut instance: AudioComponentInstance = null_mut();
        unsafe { AudioComponentInstanceNew(self.raw(), NonNull::from(&mut instance)).check()? };

        if instance.is_null() {
            return Err(CoreAudioError::from_error_kind(
                ErrorKind::ComponentNotFound,
            ));
        }

        Ok(AudioUnit {
            instance: Arc::new(UnitInstance {
                raw: instance,
                kept: Mutex::new(Vec::new()),
                connections: Mutex::new(Vec::new()),
                started: AtomicBool::new(false),
            }),
        })
    }

    fn raw(&self) -> RawComponent {
        self.0.as_ptr().cast()
    }
}

// ---- Units ------------

/// The instance behind an [`AudioUnit`], shared with the listeners and
/// connections that use it
pub(crate) struct UnitInstance {
    raw: AudioComponentInstance,
    /// What the unit was given and may still use
    /// It holds the bytes too, since some properties keep a pointer to them
    kept: Mutex<Vec<Qualifier>>,
    /// The connections from this unit to others
    connections: Mutex<Vec<Weak<ConnectedSource>>>,
    /// Whether it was ever started, so that it may render by itself
    started: AtomicBool,
}

// CoreAudio's entry points can be called from any thread, as hosts do to change
// settings while a unit renders
// `AudioUnit::render` takes `&mut self`, so that it never runs twice at once
unsafe impl Send for UnitInstance {}
unsafe impl Sync for UnitInstance {}

impl Drop for UnitInstance {
    /// Stops and disposes of the unit, before what it was given is dropped
    fn drop(&mut self) {
        unsafe {
            // Only output units can be stopped, and the rest return an error
            AudioOutputUnitStop(self.raw);
            AudioUnitUninitialize(self.raw);
            AudioComponentInstanceDispose(self.raw);
        }
    }
}

impl UnitInstance {
    /// The pointer CoreAudio knows the unit by
    pub(crate) fn raw(&self) -> AudioComponentInstance {
        self.raw
    }

    /// Keeps a value for as long as the unit uses it, and lets go of those it's
    /// done with
    pub(crate) fn keep(&self, value: Qualifier) {
        let mut kept = self.kept();

        // Dropped once the lock is released, since dropping one can run any code
        let finished: Vec<_> = kept.extract_if(.., |value| is_finished(value)).collect();
        if !is_finished(&value) {
            kept.push(value);
        }

        drop(kept);
        drop(finished);
    }

    fn kept(&self) -> MutexGuard<'_, Vec<Qualifier>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What feeds input `bus`
    fn feeding(&self, bus: u32) -> Vec<Arc<dyn KeepAlive>> {
        self.kept()
            .iter()
            .filter_map(|value| value.owner.clone())
            .filter(|owner| owner.feeds(bus))
            .collect()
    }

    /// Whether another unit may pull from this one
    fn feeds_another(&self) -> bool {
        let mut connections = self
            .connections
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        connections.retain(|connection| {
            connection
                .upgrade()
                .is_some_and(|connection| !connection.finished())
        });
        !connections.is_empty()
    }

    /// Whether nothing can be rendering the unit while it's borrowed
    ///
    /// [`AudioUnit::render`] borrows it mutably, which leaves the unit itself
    /// and the ones it feeds
    fn is_idle(&self) -> bool {
        !self.started.load(Ordering::Acquire) && !self.feeds_another()
    }
}

/// Whether a unit has no more use for a value
fn is_finished(value: &Qualifier) -> bool {
    value.owner.as_ref().is_none_or(|owner| owner.finished())
}

/// Says when something CoreAudio was using can be freed
///
/// The thread that says so may still be inside CoreAudio, reading the same
/// memory, so it's only past after a while
#[derive(Debug, Default)]
pub(crate) struct Finished(OnceLock<Option<Instant>>);

impl Finished {
    /// Far longer than a render cycle or the start of a callback takes
    const GRACE: Duration = Duration::from_secs(1);

    /// Marks it as done with, which doesn't block or allocate
    pub(crate) fn mark(&self) {
        let _ = self.0.set(Some(Instant::now()));
    }

    /// Marks it as already past, for when nothing can be using it
    fn mark_past(&self) {
        let _ = self.0.set(None);
    }

    /// Whether nothing can be using it any more
    pub(crate) fn is_past(&self) -> bool {
        self.0
            .get()
            .is_some_and(|time| time.is_none_or(|time| time.elapsed() > Self::GRACE))
    }
}

/// An instance of an audio unit, stopped and disposed of when dropped
///
/// Set its formats and callbacks first, then [`initialize`](Self::initialize)
/// it
/// An output unit renders by itself once [`start`](Self::start)ed
/// Any other unit renders when a unit it's connected to does, or with
/// [`render`](Self::render)
///
/// It has the same property methods as an
/// [`AudioObject`](crate::AudioObject), for the constants made for [`Unit`]:
/// those beginning with `UNIT_`, and the ones for a kind of unit, such as
/// `OUTPUT_UNIT_` or `MIXER_UNIT_`
///
/// Never drop one from inside one of its own callbacks
pub struct AudioUnit {
    instance: Arc<UnitInstance>,
}

impl AudioUnit {
    /// Creates the first unit that matches `description`
    ///
    /// Returns [`ErrorKind::ComponentNotFound`] if there's none
    pub fn new(description: ComponentDescription) -> Result<Self, CoreAudioError> {
        AudioComponent::find(description)
            .first()
            .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::ComponentNotFound))?
            .new_unit()
    }

    /// The component this is an instance of
    pub fn component(&self) -> Option<AudioComponent> {
        let component = unsafe { AudioComponentInstanceGetComponent(self.raw()) };
        NonNull::new(component).map(|component| AudioComponent(component.cast()))
    }

    /// The `AudioUnit` pointer, for calling CoreAudio functions this crate
    /// doesn't wrap
    ///
    /// It stays valid for as long as `self` does, and mustn't be disposed of
    pub fn as_ptr(&self) -> *mut c_void {
        self.raw().cast()
    }

    pub(crate) fn raw(&self) -> AudioComponentInstance {
        self.instance.raw
    }

    pub(crate) fn instance(&self) -> &Arc<UnitInstance> {
        &self.instance
    }

    // ---- Running ----

    /// Gets the unit ready to render
    ///
    /// Formats and the maximum frames per slice can't change afterwards, until
    /// the unit is [`uninitialize`](Self::uninitialize)d
    pub fn initialize(&self) -> Result<(), CoreAudioError> {
        unsafe { AudioUnitInitialize(self.raw()) }.check()
    }

    /// Undoes [`initialize`](Self::initialize), so that formats can change
    pub fn uninitialize(&self) -> Result<(), CoreAudioError> {
        unsafe { AudioUnitUninitialize(self.raw()) }.check()
    }

    /// Clears the unit's internal state, such as the tail of a reverb
    pub fn reset(&self) -> Result<(), CoreAudioError> {
        unsafe { AudioUnitReset(self.raw(), kAudioUnitScope_Global, 0) }.check()
    }

    /// Starts an output unit, which then renders by itself
    ///
    /// Other kinds of unit return an error
    pub fn start(&self) -> Result<(), CoreAudioError> {
        self.instance.started.store(true, Ordering::Release);
        unsafe { AudioOutputUnitStart(self.raw()) }.check()
    }

    /// Stops an output unit
    pub fn stop(&self) -> Result<(), CoreAudioError> {
        unsafe { AudioOutputUnitStop(self.raw()) }.check()
    }

    /// Renders `frames` frames from an output bus, into one buffer of samples
    /// for each channel
    ///
    /// The bus has to have a 32-bit float format with each channel in its own
    /// buffer, which is the default, and as many channels as `channels`
    /// Anything else returns [`ErrorKind::UnsupportedFormat`]
    ///
    /// `time` needs a sample time, which goes up by `frames` every call
    /// Each buffer is resized to `frames`
    ///
    /// Returns [`ErrorKind::WrongContext`] if another unit pulls from this one
    /// Disconnecting it makes it work again, up to a second later if the other
    /// unit was rendering by itself
    /// Don't call it on a unit that was [`start`](Self::start)ed
    pub fn render(
        &mut self,
        bus: u32,
        time: Time,
        frames: u32,
        channels: &mut [Vec<f32>],
    ) -> Result<(), CoreAudioError> {
        if self.instance.feeds_another() {
            return Err(CoreAudioError::from_error_kind(ErrorKind::WrongContext));
        }

        let format = self.raw_format(kAudioUnitScope_Output, bus)?;
        if !is_deinterleaved_f32(&format) || format.mChannelsPerFrame as usize != channels.len() {
            return Err(CoreAudioError::from_error_kind(
                ErrorKind::UnsupportedFormat,
            ));
        }

        let mut list = BufferList::with_capacity(channels.len());
        let list = list.fill(channels.iter_mut().map(|channel| {
            channel.resize(frames as usize, 0.0);
            AudioBuffer {
                mNumberChannels: 1,
                mDataByteSize: frames * size_of::<f32>() as u32,
                mData: channel.as_mut_ptr().cast(),
            }
        }));

        let mut flags = AudioUnitRenderActionFlags::empty();
        let mut time = time.into_raw();
        unsafe {
            AudioUnitRender(
                self.raw(),
                &mut flags,
                NonNull::from(&mut time),
                bus,
                frames,
                list,
            )
        }
        .check()
    }

    /// The stream format of one bus, as CoreAudio has it
    pub(crate) fn raw_format(
        &self,
        scope: u32,
        bus: u32,
    ) -> Result<AudioStreamBasicDescription, CoreAudioError> {
        read_unit_property(
            self.raw(),
            AudioObjectPropertyAddress {
                mSelector: kAudioUnitProperty_StreamFormat,
                mScope: scope,
                mElement: bus,
            },
            PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
            read_stream_description_raw,
        )
    }

    // ---- Parameters ----

    /// Reads a parameter, such as a volume
    ///
    /// [`UNIT_PARAMETER_LIST`](crate::UNIT_PARAMETER_LIST) lists their IDs, and
    /// [`UNIT_PARAMETER_INFO`](crate::UNIT_PARAMETER_INFO) describes them
    pub fn get_parameter(
        &self,
        id: u32,
        scope: UnitScope,
        element: u32,
    ) -> Result<f32, CoreAudioError> {
        let mut value = 0.0;
        unsafe {
            AudioUnitGetParameter(
                self.raw(),
                id,
                scope.into(),
                element,
                NonNull::from(&mut value),
            )
        }
        .check()?;
        Ok(value)
    }

    /// Sets a parameter, from the start of the next render
    pub fn set_parameter(
        &self,
        id: u32,
        scope: UnitScope,
        element: u32,
        value: f32,
    ) -> Result<(), CoreAudioError> {
        unsafe { AudioUnitSetParameter(self.raw(), id, scope.into(), element, value, 0) }.check()
    }

    // ---- Properties ----

    /// Reads a property of the unit
    ///
    /// The property constant must be [`ReadOnly`](crate::ReadOnly) or
    /// [`ReadWrite`](crate::ReadWrite)
    pub fn get_property<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
    ) -> Result<V, CoreAudioError>
    where
        A: Readable,
        E: HasAllData,
    {
        read_unit_property(self.raw(), property.address, property.size, property.read)
    }

    /// Reads a property that needs to know what to look up, such as
    /// [`UNIT_PARAMETER_ID_NAME`](crate::UNIT_PARAMETER_ID_NAME)
    ///
    /// The data starts as `value`, and comes back filled in
    pub fn translate<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
        value: V,
    ) -> Result<V, CoreAudioError>
    where
        A: Readable,
        E: HasAllData,
    {
        // Kept alive until the result has been read, since the bytes may point
        // into it
        let value = (property.encode)(value);
        read_into(
            self.raw(),
            property.address,
            value.bytes.clone(),
            property.read,
        )
    }

    /// Writes a property of the unit
    ///
    /// The property constant must be [`ReadWrite`](crate::ReadWrite) or
    /// [`WriteOnly`](crate::WriteOnly)
    ///
    /// Callbacks and buffers are kept until the unit is done with them, which
    /// for most is when it's dropped, even if another replaces them
    pub fn set_property<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
        value: V,
    ) -> Result<(), CoreAudioError>
    where
        A: Writeable,
        E: HasAllData,
    {
        let value = (property.encode)(value);
        if let Some(owner) = &value.owner {
            owner.attach(self)?;
        }

        // Only what was there before the call, since that's certain to be gone
        // after it
        let replaced = match fed_input(&property.address, &value) {
            Some(bus) => self.instance.feeding(bus),
            None => Vec::new(),
        };

        unsafe {
            AudioUnitSetProperty(
                self.raw(),
                property.address.mSelector,
                property.address.mScope,
                property.address.mElement,
                value.bytes.as_ptr().cast(),
                value.bytes.len() as u32,
            )
        }
        .check()?;

        if !replaced.is_empty() {
            let idle = self.instance.is_idle();
            replaced.iter().for_each(|owner| owner.replaced(idle));
            drop(replaced);
        }

        self.instance.keep(value);
        Ok(())
    }

    /// Returns the size in bytes of a property's data
    pub fn get_property_data_size<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
    ) -> Result<u32, CoreAudioError>
    where
        E: HasAllData,
    {
        Ok(property_info(self.raw(), property.address)?.0)
    }

    /// Whether the unit says a property can be written
    ///
    /// A unit may not allow writing a [`ReadWrite`](crate::ReadWrite) property
    pub fn is_writable<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
    ) -> Result<bool, CoreAudioError>
    where
        E: HasAllData,
    {
        Ok(property_info(self.raw(), property.address)?.1)
    }

    /// Registers a listener that delivers each new value of a property
    ///
    /// Drop the returned [`PropertyListener`] to unregister
    pub fn add_listener<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
    ) -> Result<PropertyListener<V, Unit, A>, CoreAudioError>
    where
        V: Send + 'static,
        A: Readable,
        L: CanListen,
        E: HasAllData,
    {
        PropertyListener::try_new(self, property)
    }

    /// Registers a listener that only reports that a property changed
    ///
    /// Drop the returned [`StatelessPropertyListener`] to unregister
    pub fn add_stateless_listener<V, A, L, E>(
        &self,
        property: Property<V, Unit, A, L, E>,
    ) -> Result<StatelessPropertyListener<Unit, A>, CoreAudioError>
    where
        L: CanListen,
        E: HasAllData,
    {
        StatelessPropertyListener::try_new(self, property.address)
    }

    /// Registers a listener that calls `sink` with each new value of a
    /// property, or the error reading it
    ///
    /// A unit usually calls it on the thread that changed the property, before
    /// the change returns
    ///
    /// Drop the returned [`CallbackListener`] to unregister
    pub fn add_listener_with<V, A, L, E, S>(
        &self,
        property: Property<V, Unit, A, L, E>,
        sink: S,
    ) -> Result<CallbackListener<V, Unit, A>, CoreAudioError>
    where
        V: 'static,
        A: Readable,
        L: CanListen,
        E: HasAllData,
        S: Fn(Result<V, CoreAudioError>) + Send + Sync + 'static,
    {
        CallbackListener::try_new(self, property, sink)
    }
}

// ---- Connections ------------

/// A connection that feeds one unit's output into another's input
///
/// Write it to
/// [`UNIT_INPUT_MAKE_CONNECTION`](crate::UNIT_INPUT_MAKE_CONNECTION) of the unit
/// that receives the audio
///
/// The receiving unit keeps the source alive until it's disconnected or dropped
/// itself
/// Don't connect units in a circle, because then neither is ever dropped
pub struct UnitConnection {
    source: Option<Arc<UnitInstance>>,
    output: u32,
    input: u32,
}

impl UnitConnection {
    /// Feeds bus `output` of `source` into bus `input` of the unit this is
    /// written to
    ///
    /// Use the same `input` for the property's element
    pub fn new(source: &AudioUnit, output: u32, input: u32) -> Self {
        Self {
            source: Some(source.instance.clone()),
            output,
            input,
        }
    }

    /// Removes whatever is connected to bus `input`
    pub fn disconnect(input: u32) -> Self {
        Self {
            source: None,
            output: 0,
            input,
        }
    }
}

/// The unit a connection comes from, kept by the one it goes to
struct ConnectedSource {
    source: Option<Arc<UnitInstance>>,
    /// The bus it feeds of the unit it goes to
    input: u32,
    /// Set once something else feeds that bus
    removed: Finished,
    /// Itself, for the source to keep track of
    this: Weak<Self>,
}

impl KeepAlive for ConnectedSource {
    /// Refuses to connect a unit to itself
    fn attach(&self, unit: &AudioUnit) -> Result<(), CoreAudioError> {
        if let Some(source) = &self.source {
            if Arc::ptr_eq(source, &unit.instance) {
                return Err(CoreAudioError::from_error_kind(ErrorKind::InvalidValue));
            }
            source
                .connections
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(self.this.clone());
        }
        Ok(())
    }

    fn finished(&self) -> bool {
        self.source.is_none() || self.removed.is_past()
    }

    fn feeds(&self, bus: u32) -> bool {
        self.input == bus
    }

    fn replaced(&self, idle: bool) {
        if idle {
            self.removed.mark_past();
        } else {
            self.removed.mark();
        }
    }
}

/// Serialises a [`UnitConnection`] as an `AudioUnitConnection`
pub(crate) fn encode_unit_connection(value: UnitConnection) -> Qualifier {
    let raw = AudioUnitConnection {
        sourceAudioUnit: value.source.as_ref().map_or(null_mut(), |unit| unit.raw),
        sourceOutputNumber: value.output,
        destInputNumber: value.input,
    };
    let source = Arc::new_cyclic(|this| ConnectedSource {
        source: value.source,
        input: value.input,
        removed: Finished::default(),
        this: this.clone(),
    });
    Qualifier::owned_by(struct_bytes(raw), source)
}

/// The input bus that writing `value` to the property at `address` feeds, if
/// it feeds one
fn fed_input(address: &AudioObjectPropertyAddress, value: &Qualifier) -> Option<u32> {
    if address.mSelector == kAudioUnitProperty_MakeConnection {
        let connection: AudioUnitConnection = unsafe { read_struct(&value.bytes) }.ok()?;
        Some(connection.destInputNumber)
    } else if address.mSelector == kAudioUnitProperty_SetRenderCallback {
        Some(address.mElement)
    } else {
        None
    }
}

// ---- Functions ------------

/// The size of a property's data, and whether it can be written
fn property_info(
    unit: AudioComponentInstance,
    address: AudioObjectPropertyAddress,
) -> Result<(u32, bool), CoreAudioError> {
    let mut size = 0;
    let mut writable = 0;
    unsafe {
        AudioUnitGetPropertyInfo(
            unit,
            address.mSelector,
            address.mScope,
            address.mElement,
            &mut size,
            &mut writable,
        )
    }
    .check()?;
    Ok((size, writable != 0))
}

/// Reads a property of the unit `unit` points to
pub(crate) fn read_unit_property<V>(
    unit: AudioComponentInstance,
    address: AudioObjectPropertyAddress,
    size: PropertySize,
    read: fn(&[u8]) -> Result<V, CoreAudioError>,
) -> Result<V, CoreAudioError> {
    let size = match size {
        PropertySize::Known(size) => size,
        PropertySize::Unknown => property_info(unit, address)?.0,
    };
    read_into(unit, address, vec![0; size as usize], read)
}

/// Reads a property into `buffer`, which the unit sees as the data's starting
/// value
fn read_into<V>(
    unit: AudioComponentInstance,
    address: AudioObjectPropertyAddress,
    mut buffer: Vec<u8>,
    read: fn(&[u8]) -> Result<V, CoreAudioError>,
) -> Result<V, CoreAudioError> {
    let mut size = buffer.len() as u32;
    unsafe {
        AudioUnitGetProperty(
            unit,
            address.mSelector,
            address.mScope,
            address.mElement,
            NonNull::new_unchecked(buffer.as_mut_ptr().cast()),
            NonNull::from(&mut size),
        )
    }
    .check()?;

    // The unit may have written less than the buffer holds
    buffer.truncate(size as usize);
    read(&buffer)
}
