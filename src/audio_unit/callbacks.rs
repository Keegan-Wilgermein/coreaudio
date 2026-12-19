//! Audio Unit values that are closures the unit calls
//!
//! Each of them becomes a C function or a block, along with a pointer to the
//! closure
//! The unit may call them for as long as it exists, so the
//! [`AudioUnit`] they're given to keeps them until it's dropped

// ---- Imports ------------
use super::AudioUnit;
use crate::{
    buffer_list::BufferList,
    data_types::{MIDIProtocol, RemoteControlEvent, SpeechActivity, Time},
    encode::struct_bytes,
    errors::{CoreAudioError, ErrorKind, OSStatus, OSStatusCheck},
    property::{KeepAlive, Qualifier},
    raw::FromRaw,
};
use block2::RcBlock;
use objc2_audio_toolbox::{
    AUInputSamplesInOutputCallbackStruct, AURenderCallbackStruct, AudioUnitRender,
    AudioUnitRenderActionFlags, HostCallbackInfo, kAudioUnitErr_CannotDoInCurrentContext,
};
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioTimeStamp};
use std::{
    cell::UnsafeCell,
    ffi::c_void,
    marker::PhantomData,
    ptr::{NonNull, null_mut, slice_from_raw_parts},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicPtr, Ordering},
    },
};

/// Room for this many channels when pulling input, so that doing so doesn't
/// allocate
const RESERVED_BUFFERS: usize = 256;

// ---- Render callback ------------

/// A closure that provides a bus of an audio unit with audio, or is told when
/// input is available
///
/// Write it to
/// [`UNIT_INPUT_SET_RENDER_CALLBACK`](crate::UNIT_INPUT_SET_RENDER_CALLBACK) to
/// fill a bus, or to
/// [`OUTPUT_UNIT_SET_INPUT_CALLBACK`](crate::OUTPUT_UNIT_SET_INPUT_CALLBACK) to
/// hear about input from a device
pub struct UnitRenderCallback(Arc<RenderState>);

/// The closure inside a [`UnitRenderCallback`]
type RenderClosure = Box<dyn FnMut(&mut UnitRender) + Send>;

/// What the C callback gets a pointer to
struct RenderState {
    callback: UnsafeCell<RenderClosure>,
    /// Memory for the list [`UnitRender::pull_input`] passes on
    input_list: UnsafeCell<BufferList>,
    /// The unit it was given to, as long as that unit is alive
    unit: AtomicPtr<c_void>,
    /// Whether the callback is running, so that it never runs twice at once
    busy: AtomicBool,
}

// `busy` lets one thread at a time at the cells, and the closure is `Send`
unsafe impl Send for RenderState {}
unsafe impl Sync for RenderState {}

impl KeepAlive for RenderState {
    fn attach(&self, unit: &AudioUnit) -> Result<(), CoreAudioError> {
        self.unit.store(unit.raw().cast(), Ordering::Release);
        Ok(())
    }

    fn finished(&self) -> bool {
        false
    }
}

impl UnitRenderCallback {
    /// Calls `callback` on the render thread every cycle
    ///
    /// Like an IO proc, it mustn't block or allocate
    pub fn new(callback: impl FnMut(&mut UnitRender) + Send + 'static) -> Self {
        Self(Arc::new(RenderState {
            callback: UnsafeCell::new(Box::new(callback)),
            input_list: UnsafeCell::new(BufferList::with_capacity(RESERVED_BUFFERS)),
            unit: AtomicPtr::new(null_mut()),
            busy: AtomicBool::new(false),
        }))
    }
}

/// One render cycle, as a [`UnitRenderCallback`] sees it
pub struct UnitRender<'a> {
    flags: NonNull<AudioUnitRenderActionFlags>,
    time_stamp: NonNull<AudioTimeStamp>,
    bus: u32,
    frames: u32,
    buffers: &'a mut [AudioBuffer],
    input_list: &'a mut BufferList,
    unit: *mut c_void,
}

impl UnitRender<'_> {
    /// The time the first frame is for
    pub fn time(&self) -> Time {
        Time::from_raw(unsafe { *self.time_stamp.as_ref() })
    }

    /// The bus the audio is for, or comes from
    pub fn bus(&self) -> u32 {
        self.bus
    }

    /// The number of frames to render
    pub fn frames(&self) -> u32 {
        self.frames
    }

    /// The number of buffers to fill
    ///
    /// There's one for each channel, unless the bus has an interleaved format
    /// An input callback has none: use [`pull_input`](Self::pull_input)
    pub fn buffer_count(&self) -> usize {
        self.buffers.len()
    }

    /// The number of channels interleaved in a buffer
    pub fn channels(&self, buffer: usize) -> u32 {
        self.buffers
            .get(buffer)
            .map_or(0, |buffer| buffer.mNumberChannels)
    }

    /// The bytes of a buffer, in the format of the bus
    ///
    /// Empty if there's no such buffer, or the unit provided no memory for it
    pub fn bytes(&mut self, buffer: usize) -> &mut [u8] {
        match self.buffers.get_mut(buffer) {
            Some(buffer) if !buffer.mData.is_null() => unsafe {
                std::slice::from_raw_parts_mut(buffer.mData.cast(), buffer.mDataByteSize as usize)
            },
            _ => &mut [],
        }
    }

    /// The samples of a buffer, if the bus has a 32-bit float format, which is
    /// the default
    ///
    /// Any other format gives meaningless numbers, so use
    /// [`bytes`](Self::bytes) for those
    pub fn samples(&mut self, buffer: usize) -> &mut [f32] {
        // Every bit pattern is a valid `f32`, and units align their buffers
        // Any bytes that aren't a whole aligned sample are left out
        unsafe { self.bytes(buffer).align_to_mut::<f32>() }.1
    }

    /// Fills every buffer with silence, and tells the unit so that it can skip
    /// processing it
    pub fn silence(&mut self) {
        for buffer in 0..self.buffers.len() {
            self.bytes(buffer).fill(0);
        }
        unsafe {
            *self.flags.as_mut() |= AudioUnitRenderActionFlags::UnitRenderAction_OutputIsSilence;
        }
    }

    /// Fetches the input an input callback was told about, one buffer of
    /// samples for each channel
    ///
    /// The output side of the bus has to have a 32-bit float format with each
    /// channel in its own buffer, and as many channels as `channels`
    ///
    /// Each buffer is resized to [`frames`](Self::frames)
    /// Give them enough capacity beforehand, so that doesn't allocate
    pub fn pull_input(&mut self, channels: &mut [Vec<f32>]) -> Result<(), CoreAudioError> {
        if self.unit.is_null() || channels.len() > RESERVED_BUFFERS {
            return Err(CoreAudioError::from_error_kind(ErrorKind::WrongContext));
        }

        let frames = self.frames as usize;
        let list = self.input_list.fill(channels.iter_mut().map(|channel| {
            channel.resize(frames, 0.0);
            AudioBuffer {
                mNumberChannels: 1,
                mDataByteSize: (frames * size_of::<f32>()) as u32,
                mData: channel.as_mut_ptr().cast(),
            }
        }));

        unsafe {
            AudioUnitRender(
                self.unit.cast(),
                self.flags.as_ptr(),
                self.time_stamp,
                self.bus,
                self.frames,
                list,
            )
            .check()
        }
    }
}

/// Serialises a [`UnitRenderCallback`] as an `AURenderCallbackStruct`
pub(crate) fn encode_unit_render_callback(value: UnitRenderCallback) -> Qualifier {
    let raw = AURenderCallbackStruct {
        inputProc: Some(render_callback),
        inputProcRefCon: Arc::as_ptr(&value.0) as *mut c_void,
    };
    Qualifier::owned_by(struct_bytes(raw), value.0)
}

/// Called by the unit on its render thread
unsafe extern "C-unwind" fn render_callback(
    user_data: NonNull<c_void>,
    flags: NonNull<AudioUnitRenderActionFlags>,
    time_stamp: NonNull<AudioTimeStamp>,
    bus: u32,
    frames: u32,
    list: *mut AudioBufferList,
) -> OSStatus {
    let state: &RenderState = unsafe { user_data.cast().as_ref() };

    // A bus only renders on one thread at a time, unless `AudioUnit::render` is
    // called while the unit is running
    if state.busy.swap(true, Ordering::Acquire) {
        return kAudioUnitErr_CannotDoInCurrentContext;
    }

    let buffers: &mut [AudioBuffer] = if list.is_null() {
        &mut []
    } else {
        unsafe {
            std::slice::from_raw_parts_mut(
                (&raw mut (*list).mBuffers).cast(),
                (*list).mNumberBuffers as usize,
            )
        }
    };

    let mut render = UnitRender {
        flags,
        time_stamp,
        bus,
        frames,
        buffers,
        input_list: unsafe { &mut *state.input_list.get() },
        unit: state.unit.load(Ordering::Acquire),
    };
    unsafe { (*state.callback.get())(&mut render) };

    state.busy.store(false, Ordering::Release);
    0
}

// ---- Host callbacks ------------

/// Where the host is in the music
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostBeat {
    /// The current beat
    pub beat: f64,
    /// The tempo in beats per minute
    pub tempo: f64,
}

/// Where the host is in the current bar
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostMusicalTime {
    /// The number of samples until the next beat
    pub samples_to_next_beat: u32,
    /// The upper number of the time signature
    pub numerator: f32,
    /// The lower number of the time signature
    pub denominator: u32,
    /// The beat the current bar started on
    pub bar_start_beat: f64,
}

/// What the host's transport is doing
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HostTransport {
    /// Whether it's playing
    pub playing: bool,
    /// Whether it's recording
    pub recording: bool,
    /// Whether it started, stopped or jumped since the last render
    pub changed: bool,
    /// The current sample in the host's timeline
    pub sample: f64,
    /// The beats a loop starts and ends on, while looping
    pub cycle: Option<(f64, f64)>,
}

/// The closure inside [`UnitHostCallbacks`] for one kind of question
type HostClosure<T> = Box<dyn Fn() -> Option<T> + Send + Sync>;

/// Closures an audio unit uses to ask the host about beat and transport
///
/// They run on the render thread, so they mustn't block or allocate
/// Each one can return `None` when the host doesn't know
///
/// Write them to [`UNIT_HOST_CALLBACKS`](crate::UNIT_HOST_CALLBACKS)
#[derive(Default)]
pub struct UnitHostCallbacks {
    beat: Option<HostClosure<HostBeat>>,
    musical_time: Option<HostClosure<HostMusicalTime>>,
    transport: Option<HostClosure<HostTransport>>,
}

impl UnitHostCallbacks {
    /// Answers nothing until given closures to
    pub fn new() -> Self {
        Self::default()
    }

    /// Answers where the host is in the music
    pub fn on_beat(mut self, beat: impl Fn() -> Option<HostBeat> + Send + Sync + 'static) -> Self {
        self.beat = Some(Box::new(beat));
        self
    }

    /// Answers where the host is in the current bar
    pub fn on_musical_time(
        mut self,
        musical_time: impl Fn() -> Option<HostMusicalTime> + Send + Sync + 'static,
    ) -> Self {
        self.musical_time = Some(Box::new(musical_time));
        self
    }

    /// Answers what the host's transport is doing
    pub fn on_transport(
        mut self,
        transport: impl Fn() -> Option<HostTransport> + Send + Sync + 'static,
    ) -> Self {
        self.transport = Some(Box::new(transport));
        self
    }
}

/// Serialises [`UnitHostCallbacks`] as a `HostCallbackInfo`
pub(crate) fn encode_unit_host_callbacks(value: UnitHostCallbacks) -> Qualifier {
    let value = Box::new(value);
    let raw = HostCallbackInfo {
        hostUserData: &raw const *value as *mut c_void,
        beatAndTempoProc: value.beat.as_ref().map(|_| host_beat as _),
        musicalTimeLocationProc: value.musical_time.as_ref().map(|_| host_musical_time as _),
        transportStateProc: value.transport.as_ref().map(|_| host_transport as _),
        transportStateProc2: value.transport.as_ref().map(|_| host_transport_2 as _),
    };
    Qualifier::holding_for_life(struct_bytes(raw), value)
}

/// Writes to a place the unit may have left out
unsafe fn write_out<T>(place: *mut T, value: T) {
    if !place.is_null() {
        unsafe { place.write(value) };
    }
}

unsafe extern "C-unwind" fn host_beat(
    user_data: *mut c_void,
    beat: *mut f64,
    tempo: *mut f64,
) -> OSStatus {
    let callbacks = unsafe { &*(user_data as *const UnitHostCallbacks) };
    let Some(now) = callbacks.beat.as_ref().and_then(|callback| callback()) else {
        return kAudioUnitErr_CannotDoInCurrentContext;
    };

    unsafe {
        write_out(beat, now.beat);
        write_out(tempo, now.tempo);
    }
    0
}

unsafe extern "C-unwind" fn host_musical_time(
    user_data: *mut c_void,
    samples_to_next_beat: *mut u32,
    numerator: *mut f32,
    denominator: *mut u32,
    bar_start_beat: *mut f64,
) -> OSStatus {
    let callbacks = unsafe { &*(user_data as *const UnitHostCallbacks) };
    let Some(now) = callbacks
        .musical_time
        .as_ref()
        .and_then(|callback| callback())
    else {
        return kAudioUnitErr_CannotDoInCurrentContext;
    };

    unsafe {
        write_out(samples_to_next_beat, now.samples_to_next_beat);
        write_out(numerator, now.numerator);
        write_out(denominator, now.denominator);
        write_out(bar_start_beat, now.bar_start_beat);
    }
    0
}

unsafe extern "C-unwind" fn host_transport(
    user_data: *mut c_void,
    playing: *mut u8,
    changed: *mut u8,
    sample: *mut f64,
    cycling: *mut u8,
    cycle_start: *mut f64,
    cycle_end: *mut f64,
) -> OSStatus {
    unsafe {
        host_transport_2(
            user_data,
            playing,
            null_mut(),
            changed,
            sample,
            cycling,
            cycle_start,
            cycle_end,
        )
    }
}

#[allow(clippy::too_many_arguments)] // CoreAudio decides the signature
unsafe extern "C-unwind" fn host_transport_2(
    user_data: *mut c_void,
    playing: *mut u8,
    recording: *mut u8,
    changed: *mut u8,
    sample: *mut f64,
    cycling: *mut u8,
    cycle_start: *mut f64,
    cycle_end: *mut f64,
) -> OSStatus {
    let callbacks = unsafe { &*(user_data as *const UnitHostCallbacks) };
    let Some(now) = callbacks.transport.as_ref().and_then(|callback| callback()) else {
        return kAudioUnitErr_CannotDoInCurrentContext;
    };
    let (start, end) = now.cycle.unwrap_or_default();

    unsafe {
        write_out(playing, now.playing.into());
        write_out(recording, now.recording.into());
        write_out(changed, now.changed.into());
        write_out(sample, now.sample);
        write_out(cycling, now.cycle.is_some().into());
        write_out(cycle_start, start);
        write_out(cycle_end, end);
    }
    0
}

// ---- MIDI output ------------

/// One MIDI 1.0 packet from an audio unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MIDIPacket<'a> {
    /// When the events happen, in samples from the start of the render
    pub time: u64,
    /// The MIDI messages, back to back
    pub data: &'a [u8],
}

/// Goes through the packets in a `MIDIPacketList`
#[derive(Debug, Clone)]
pub struct MIDIPackets<'a> {
    next: *const u8,
    remaining: u32,
    _list: PhantomData<&'a [u8]>,
}

impl MIDIPackets<'_> {
    /// # Safety
    /// `list` must point to a valid `MIDIPacketList` that outlives the result
    unsafe fn new(list: *const u8) -> Self {
        Self {
            next: unsafe { list.add(size_of::<u32>()) },
            remaining: unsafe { list.cast::<u32>().read_unaligned() },
            _list: PhantomData,
        }
    }
}

impl<'a> Iterator for MIDIPackets<'a> {
    type Item = MIDIPacket<'a>;

    /// A packet is an 8 byte time, a 2 byte length, and that many bytes
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining = self.remaining.checked_sub(1)?;

        unsafe {
            let time = self.next.cast::<u64>().read_unaligned();
            let length = self.next.add(8).cast::<u16>().read_unaligned() as usize;
            let data = self.next.add(10);
            let end = data.add(length);

            // Packets are four byte aligned on Apple silicon, and packed on
            // Intel
            self.next = if cfg!(target_arch = "aarch64") {
                end.add(end.align_offset(4))
            } else {
                end
            };

            Some(MIDIPacket {
                time,
                data: &*slice_from_raw_parts(data, length),
            })
        }
    }
}

/// The closure inside a [`MIDIOutputCallback`]
type MIDIOutputClosure = Box<dyn Fn(Time, u32, MIDIPackets) + Send + Sync>;

/// A closure that receives the MIDI 1.0 an audio unit puts out
///
/// Write it to [`UNIT_MIDI_OUTPUT_CALLBACK`](crate::UNIT_MIDI_OUTPUT_CALLBACK)
pub struct MIDIOutputCallback(Box<MIDIOutputClosure>);

impl MIDIOutputCallback {
    /// Calls `callback` with the time of the render, the number of the MIDI
    /// output, and the packets it put out
    ///
    /// It runs on the render thread, so it mustn't block or allocate
    pub fn new(callback: impl Fn(Time, u32, MIDIPackets) + Send + Sync + 'static) -> Self {
        Self(Box::new(Box::new(callback)))
    }
}

/// CoreAudio's `AUMIDIOutputCallbackStruct`, which the bindings only have with
/// CoreMIDI
#[repr(C)]
struct RawMIDIOutputCallback {
    callback:
        unsafe extern "C-unwind" fn(*mut c_void, *const AudioTimeStamp, u32, *const u8) -> OSStatus,
    user_data: *mut c_void,
}

/// Serialises a [`MIDIOutputCallback`] as an `AUMIDIOutputCallbackStruct`
pub(crate) fn encode_midi_output_callback(value: MIDIOutputCallback) -> Qualifier {
    let raw = RawMIDIOutputCallback {
        callback: midi_output,
        user_data: &raw const *value.0 as *mut c_void,
    };
    Qualifier::holding_for_life(struct_bytes(raw), value.0)
}

unsafe extern "C-unwind" fn midi_output(
    user_data: *mut c_void,
    time_stamp: *const AudioTimeStamp,
    output: u32,
    list: *const u8,
) -> OSStatus {
    let callback = unsafe { &*(user_data as *const MIDIOutputClosure) };
    if !list.is_null() {
        let time = unsafe { time_stamp.as_ref() }
            .map(|time| Time::from_raw(*time))
            .unwrap_or_default();
        callback(time, output, unsafe { MIDIPackets::new(list) });
    }
    0
}

/// One packet of Universal MIDI from an audio unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MIDIEventPacket<'a> {
    /// When the events happen, relative to the time of the whole list
    pub time: u64,
    /// The Universal MIDI Packets, back to back
    pub words: &'a [u32],
}

/// Goes through the packets in a `MIDIEventList`
#[derive(Debug, Clone)]
pub struct MIDIEvents<'a> {
    protocol: MIDIProtocol,
    next: *const u8,
    remaining: u32,
    _list: PhantomData<&'a [u32]>,
}

impl MIDIEvents<'_> {
    /// # Safety
    /// `list` must point to a valid `MIDIEventList` that outlives the result
    unsafe fn new(list: *const u8) -> Self {
        unsafe {
            Self {
                protocol: list.cast::<i32>().read_unaligned().into(),
                next: list.add(8),
                remaining: list.add(4).cast::<u32>().read_unaligned(),
                _list: PhantomData,
            }
        }
    }

    /// The MIDI protocol the events are in
    pub fn protocol(&self) -> MIDIProtocol {
        self.protocol
    }
}

impl<'a> Iterator for MIDIEvents<'a> {
    type Item = MIDIEventPacket<'a>;

    /// A packet is an 8 byte time, a 4 byte count, and that many words
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining = self.remaining.checked_sub(1)?;

        unsafe {
            let time = self.next.cast::<u64>().read_unaligned();
            let count = self.next.add(8).cast::<u32>().read_unaligned() as usize;
            let words = self.next.add(12).cast::<u32>();
            self.next = words.add(count).cast();

            Some(MIDIEventPacket {
                time,
                words: &*slice_from_raw_parts(words, count),
            })
        }
    }
}

/// A closure that receives the Universal MIDI an audio unit puts out
///
/// Write it to
/// [`UNIT_MIDI_OUTPUT_EVENT_LIST_CALLBACK`](crate::UNIT_MIDI_OUTPUT_EVENT_LIST_CALLBACK)
pub struct MIDIEventListCallback(RcBlock<dyn Fn(i64, u8, *const c_void) -> OSStatus>);

impl MIDIEventListCallback {
    /// Calls `callback` with the sample time of the events, the number of the
    /// virtual cable, and the events
    ///
    /// It runs on the render thread, so it mustn't block or allocate
    pub fn new(callback: impl Fn(i64, u8, MIDIEvents) + Send + Sync + 'static) -> Self {
        Self(RcBlock::new(
            move |time: i64, cable: u8, list: *const c_void| {
                if !list.is_null() {
                    callback(time, cable, unsafe { MIDIEvents::new(list.cast()) });
                }
                0
            },
        ))
    }
}

/// Serialises a [`MIDIEventListCallback`] as an `AUMIDIEventListBlock`
pub(crate) fn encode_midi_event_list_callback(value: MIDIEventListCallback) -> Qualifier {
    encode_block(value.0)
}

// ---- Other C callbacks ------------

/// The closure inside an [`InputSamplesInOutputCallback`]
type InputSamplesClosure = Box<dyn Fn(Time, f64, f64) + Send + Sync>;

/// A closure told which input samples ended up in a render's output
///
/// Write it to
/// [`UNIT_INPUT_SAMPLES_IN_OUTPUT`](crate::UNIT_INPUT_SAMPLES_IN_OUTPUT)
pub struct InputSamplesInOutputCallback(Box<InputSamplesClosure>);

impl InputSamplesInOutputCallback {
    /// Calls `callback` with the time of the output, then the first and last
    /// input sample that's in it
    ///
    /// It runs on the render thread, so it mustn't block or allocate
    pub fn new(callback: impl Fn(Time, f64, f64) + Send + Sync + 'static) -> Self {
        Self(Box::new(Box::new(callback)))
    }
}

/// Serialises an [`InputSamplesInOutputCallback`] as an
/// `AUInputSamplesInOutputCallbackStruct`
pub(crate) fn encode_input_samples_in_output_callback(
    value: InputSamplesInOutputCallback,
) -> Qualifier {
    let raw = AUInputSamplesInOutputCallbackStruct {
        inputToOutputCallback: Some(input_samples),
        userData: &raw const *value.0 as *mut c_void,
    };
    Qualifier::holding_for_life(struct_bytes(raw), value.0)
}

unsafe extern "C-unwind" fn input_samples(
    user_data: NonNull<c_void>,
    time_stamp: NonNull<AudioTimeStamp>,
    first: f64,
    last: f64,
) {
    let callback: &InputSamplesClosure = unsafe { user_data.cast().as_ref() };
    callback(Time::from_raw(unsafe { *time_stamp.as_ref() }), first, last);
}

/// The closure inside [`MIDICallbacks`] for ordinary messages
type MIDIEventClosure = Box<dyn Fn(MIDIInputEvent) + Send + Sync>;

/// The closure inside [`MIDICallbacks`] for system exclusive messages
type MIDISysExClosure = Box<dyn Fn(&[u8]) + Send + Sync>;

/// The closures inside [`MIDICallbacks`]
struct MIDIInputClosures {
    event: MIDIEventClosure,
    sys_ex: MIDISysExClosure,
}

/// A MIDI message from a host app
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MIDIInputEvent {
    /// The status byte
    pub status: u32,
    /// The first data byte
    pub data1: u32,
    /// The second data byte
    pub data2: u32,
    /// The sample in the next render the message is for
    pub sample_offset: u32,
}

/// Closures that receive MIDI from a host app
///
/// Write them to
/// [`OUTPUT_UNIT_MIDI_CALLBACKS`](crate::OUTPUT_UNIT_MIDI_CALLBACKS)
pub struct MIDICallbacks(Box<MIDIInputClosures>);

impl MIDICallbacks {
    /// Calls `event` with each MIDI message, and `sys_ex` with the bytes of each
    /// system exclusive one
    pub fn new(
        event: impl Fn(MIDIInputEvent) + Send + Sync + 'static,
        sys_ex: impl Fn(&[u8]) + Send + Sync + 'static,
    ) -> Self {
        Self(Box::new(MIDIInputClosures {
            event: Box::new(event),
            sys_ex: Box::new(sys_ex),
        }))
    }
}

/// Serialises [`MIDICallbacks`] as `AudioOutputUnitMIDICallbacks`
pub(crate) fn encode_midi_callbacks(value: MIDICallbacks) -> Qualifier {
    let raw = objc2_audio_toolbox::AudioOutputUnitMIDICallbacks {
        userData: &raw const *value.0 as *mut c_void,
        MIDIEventProc: midi_event,
        MIDISysExProc: midi_sys_ex,
    };
    Qualifier::holding_for_life(struct_bytes(raw), value.0)
}

unsafe extern "C-unwind" fn midi_event(
    user_data: *mut c_void,
    status: u32,
    data1: u32,
    data2: u32,
    sample_offset: u32,
) {
    let callbacks = unsafe { &*(user_data as *const MIDIInputClosures) };
    (callbacks.event)(MIDIInputEvent {
        status,
        data1,
        data2,
        sample_offset,
    });
}

unsafe extern "C-unwind" fn midi_sys_ex(user_data: *mut c_void, data: NonNull<u8>, length: u32) {
    let callbacks = unsafe { &*(user_data as *const MIDIInputClosures) };
    (callbacks.sys_ex)(unsafe { std::slice::from_raw_parts(data.as_ptr(), length as usize) });
}

// ---- Blocks ------------

/// Serialises a block as the pointer CoreAudio takes
fn encode_block<F: ?Sized + 'static>(block: RcBlock<F>) -> Qualifier {
    let pointer = RcBlock::as_ptr(&block) as *const c_void as usize;
    Qualifier::holding_for_life(pointer.to_ne_bytes().to_vec(), block)
}

/// A closure told about remote control buttons
///
/// Write it to
/// [`UNIT_REMOTE_CONTROL_EVENT_LISTENER`](crate::UNIT_REMOTE_CONTROL_EVENT_LISTENER)
pub struct RemoteControlEventListener(RcBlock<dyn Fn(u32)>);

impl RemoteControlEventListener {
    /// Calls `listener` with each button that's pressed
    pub fn new(listener: impl Fn(RemoteControlEvent) + Send + Sync + 'static) -> Self {
        Self(RcBlock::new(move |event: u32| listener(event.into())))
    }
}

/// Serialises a [`RemoteControlEventListener`] as a block
pub(crate) fn encode_remote_control_event_listener(value: RemoteControlEventListener) -> Qualifier {
    encode_block(value.0)
}

/// A closure told when someone starts or stops talking while muted
///
/// Write it to
/// [`VOICE_UNIT_MUTED_SPEECH_ACTIVITY_LISTENER`](crate::VOICE_UNIT_MUTED_SPEECH_ACTIVITY_LISTENER)
pub struct MutedSpeechActivityListener(RcBlock<dyn Fn(u32)>);

impl MutedSpeechActivityListener {
    /// Calls `listener` each time someone starts or stops talking
    pub fn new(listener: impl Fn(SpeechActivity) + Send + Sync + 'static) -> Self {
        Self(RcBlock::new(move |event: u32| listener(event.into())))
    }
}

/// Serialises a [`MutedSpeechActivityListener`] as a block
pub(crate) fn encode_muted_speech_activity_listener(
    value: MutedSpeechActivityListener,
) -> Qualifier {
    encode_block(value.0)
}

/// A closure that receives the view controller of a version 3 audio unit
///
/// Write it to
/// [`UNIT_REQUEST_VIEW_CONTROLLER`](crate::UNIT_REQUEST_VIEW_CONTROLLER)
pub struct ViewControllerRequest(RcBlock<dyn Fn(*mut c_void)>);

impl ViewControllerRequest {
    /// Calls `receiver` with the unit's `NSViewController`, or a null pointer if
    /// it has none
    ///
    /// The pointer is only valid during the call, so retain the controller to
    /// keep it
    /// The call may come on any thread, but the controller belongs to the main
    /// one
    pub fn new(receiver: impl Fn(*mut c_void) + Send + Sync + 'static) -> Self {
        Self(RcBlock::new(receiver))
    }
}

/// Serialises a [`ViewControllerRequest`] as a block
pub(crate) fn encode_view_controller_request(value: ViewControllerRequest) -> Qualifier {
    encode_block(value.0)
}

// ---- Pointers the unit provides ------------

/// The block the system calls when an audio unit's render context changes
///
/// It's only for the system, so there's nothing to do with it other than see
/// that it's there
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderContextObserver(pub(crate) usize);

/// The function an audio unit uses for one of the audio unit calls
///
/// Calling it directly skips the cost of dispatching the call
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitFunctionPointer(pub(crate) usize);

impl UnitFunctionPointer {
    /// The function, which takes the unit's own storage as its first argument
    ///
    /// Its other arguments are those of the call it was read for
    pub fn as_ptr(self) -> *const c_void {
        self.0 as *const c_void
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Packets of every length are read back, along with the padding between
    /// them
    #[test]
    fn midi_packets() {
        let mut list = vec![0u32; 32];
        let packets: [(u64, &[u8]); 3] = [(5, &[0x90, 60, 127]), (6, &[0xf8]), (9, &[0xb0, 7])];

        let base: *mut u8 = list.as_mut_ptr().cast();
        let mut offset = 4;
        unsafe { base.cast::<u32>().write(packets.len() as u32) };
        for (time, data) in packets {
            unsafe {
                base.add(offset).cast::<u64>().write_unaligned(time);
                base.add(offset + 8)
                    .cast::<u16>()
                    .write_unaligned(data.len() as u16);
                base.add(offset + 10).copy_from(data.as_ptr(), data.len());
            }
            offset += 10 + data.len();
            if cfg!(target_arch = "aarch64") {
                offset = offset.next_multiple_of(4);
            }
        }

        let read: Vec<(u64, &[u8])> = unsafe { MIDIPackets::new(base) }
            .map(|packet| (packet.time, packet.data))
            .collect();
        assert_eq!(read, packets);
    }

    /// Event packets hold a different number of words each
    #[test]
    fn midi_events() {
        let list: [u32; 11] = [2, 2, 7, 0, 1, 0x1234, 8, 0, 2, 0x5678, 0x9abc];

        let events = unsafe { MIDIEvents::new(list.as_ptr().cast()) };
        assert_eq!(events.protocol(), MIDIProtocol::MIDI2);

        let read: Vec<(u64, &[u32])> = events.map(|packet| (packet.time, packet.words)).collect();
        assert_eq!(read, [(7, &[0x1234][..]), (8, &[0x5678, 0x9abc][..])]);
    }
}
