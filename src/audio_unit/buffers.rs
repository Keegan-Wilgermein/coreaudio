//! Audio Unit values that own memory or files the unit goes on using

// ---- Imports ------------
use super::{AudioUnit, Finished};
use crate::{
    buffer_list::BufferList,
    data_types::{StreamDescription, Time},
    encode::{path_url, struct_bytes},
    errors::{CoreAudioError, ErrorKind, OSStatus, OSStatusCheck},
    property::{KeepAlive, Qualifier},
    raw::{FromRaw, IntoRaw},
    read::read_struct,
};
use core_foundation::base::TCFType;
use objc2_audio_toolbox::{
    AUScheduledAudioSliceFlags, AudioFileClose, AudioFileGetProperty, AudioFileID,
    AudioFileOpenURL, AudioFilePermissions, kAudioFilePropertyAudioDataPacketCount,
    kAudioFilePropertyDataFormat, kAudioUnitScope_Output,
};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioFormatFlags, AudioStreamBasicDescription, AudioTimeStamp,
    kAudioFormatFlagIsFloat, kAudioFormatFlagIsNonInterleaved, kAudioFormatLinearPCM,
};
use std::{
    ffi::c_void,
    path::Path,
    ptr::{NonNull, null_mut},
    sync::Arc,
};

// ---- External buffer ------------

/// Memory for an audio unit to use when it pulls input from a callback
///
/// The unit keeps it for as long as it needs
#[derive(Debug)]
pub struct UnitExternalBuffer {
    /// Sixteen bytes at a time, so it's aligned for any sample format
    memory: Vec<u128>,
}

impl UnitExternalBuffer {
    /// Allocates at least `size` bytes of zeros
    ///
    /// There should be room for a whole slice of every channel
    pub fn new(size: usize) -> Self {
        Self {
            memory: vec![0; size.div_ceil(size_of::<u128>())],
        }
    }

    /// The size of the buffer in bytes
    pub fn size(&self) -> usize {
        self.memory.len() * size_of::<u128>()
    }
}

/// Serialises a [`UnitExternalBuffer`] as an `AudioUnitExternalBuffer`
pub(crate) fn encode_unit_external_buffer(mut value: UnitExternalBuffer) -> Qualifier {
    let raw = objc2_audio_toolbox::AudioUnitExternalBuffer {
        buffer: NonNull::new(value.memory.as_mut_ptr().cast()).unwrap_or(NonNull::dangling()),
        size: value.size() as u32,
    };
    Qualifier::holding_for_life(struct_bytes(raw), value)
}

// ---- Audio file ------------

/// Closes the file when the last [`AudioFile`] using it is dropped
#[derive(Debug)]
struct OpenFile(AudioFileID);

// The Audio File functions can be called from any thread
unsafe impl Send for OpenFile {}
unsafe impl Sync for OpenFile {}

impl Drop for OpenFile {
    fn drop(&mut self) {
        unsafe { AudioFileClose(self.0) };
    }
}

/// An audio file, open for reading
///
/// Write it to [`FILE_PLAYER_FILE_IDS`](crate::FILE_PLAYER_FILE_IDS), then
/// schedule parts of it with a [`ScheduledFileRegion`]
///
/// Clones share the same open file, which closes once they're all dropped and
/// no unit uses it
#[derive(Debug, Clone)]
pub struct AudioFile(Arc<OpenFile>);

impl AudioFile {
    /// Opens the file at `path` for reading
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CoreAudioError> {
        let url = path_url(path.as_ref())
            .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::InvalidFile))?;

        let mut id: AudioFileID = null_mut();
        unsafe {
            AudioFileOpenURL(
                &*url.as_concrete_TypeRef().cast(),
                AudioFilePermissions::ReadPermission,
                0,
                NonNull::from(&mut id),
            )
            .check()?;
        }
        Ok(Self(Arc::new(OpenFile(id))))
    }

    /// The `AudioFileID`, which stays valid for as long as `self` does
    pub(super) fn id(&self) -> AudioFileID {
        self.0.0
    }

    /// The format of the audio in the file
    pub fn format(&self) -> Result<StreamDescription, CoreAudioError> {
        self.raw_format().map(StreamDescription::from_raw)
    }

    /// The number of sample frames in the file
    ///
    /// For compressed files it includes any silence the encoder added
    ///
    /// Returns [`ErrorKind::UnsupportedFormat`] for a format where packets can
    /// have different numbers of frames
    pub fn frames(&self) -> Result<u64, CoreAudioError> {
        let frames_per_packet = self.raw_format()?.mFramesPerPacket;
        if frames_per_packet == 0 {
            return Err(CoreAudioError::from_error_kind(
                ErrorKind::UnsupportedFormat,
            ));
        }

        let packets: u64 = self.property(kAudioFilePropertyAudioDataPacketCount)?;
        Ok(packets * u64::from(frames_per_packet))
    }

    fn raw_format(&self) -> Result<AudioStreamBasicDescription, CoreAudioError> {
        self.property(kAudioFilePropertyDataFormat)
    }

    /// Reads a property of the file that's a plain number or structure
    fn property<T: Copy>(&self, id: u32) -> Result<T, CoreAudioError> {
        let mut bytes = vec![0u8; size_of::<T>()];
        let mut size = bytes.len() as u32;
        unsafe {
            AudioFileGetProperty(
                self.id(),
                id,
                NonNull::from(&mut size),
                NonNull::new_unchecked(bytes.as_mut_ptr().cast()),
            )
            .check()?;
            read_struct(&bytes[..size as usize])
        }
    }
}

/// Serialises a list of [`AudioFile`]s as a packed array of `AudioFileID`s
pub(crate) fn encode_vec_audio_file(value: Vec<AudioFile>) -> Qualifier {
    let bytes = value
        .iter()
        .flat_map(|file| (file.id() as usize).to_ne_bytes())
        .collect();
    Qualifier::holding_for_life(bytes, value)
}

// ---- Scheduled audio slice ------------

/// CoreAudio's `ScheduledAudioSlice`, which the bindings leave out
#[repr(C)]
struct RawSlice {
    time: AudioTimeStamp,
    completion: Option<unsafe extern "C-unwind" fn(*mut c_void, *mut RawSlice)>,
    user_data: *mut c_void,
    flags: AUScheduledAudioSliceFlags,
    reserved: u32,
    internal: *mut c_void,
    frames: u32,
    buffers: *mut AudioBufferList,
}

/// Called when a slice is done with
type SliceCompletion = Box<dyn Fn() + Send + Sync>;

/// A buffer of audio for a scheduled sound player to play at a certain time
///
/// Write it to
/// [`SCHEDULED_PLAYER_SCHEDULE_SLICE`](crate::SCHEDULED_PLAYER_SCHEDULE_SLICE)
///
/// The unit keeps the audio until it has played
pub struct ScheduledAudioSlice {
    time: Time,
    channels: Vec<Vec<f32>>,
    flags: AUScheduledAudioSliceFlags,
    completion: Option<SliceCompletion>,
}

impl ScheduledAudioSlice {
    /// Schedules `channels`, one buffer of samples for each, to play at `time`
    ///
    /// Only the sample time matters, and it counts from the player's
    /// [`SCHEDULED_PLAYER_START_TIME_STAMP`](crate::SCHEDULED_PLAYER_START_TIME_STAMP)
    /// `None` plays it as soon as the slices before it are done
    ///
    /// The player's output format has to be 32-bit float with each channel in
    /// its own buffer, and have the same number of channels as this
    /// If the channels have different lengths, the shortest one decides how
    /// much plays
    pub fn new(time: Option<Time>, channels: Vec<Vec<f32>>) -> Self {
        Self {
            time: time.unwrap_or_default(),
            channels,
            flags: AUScheduledAudioSliceFlags::empty(),
            completion: None,
        }
    }

    /// Plays the slice over and over until another interrupts it
    pub fn looping(mut self) -> Self {
        self.flags |= AUScheduledAudioSliceFlags::ScheduledAudioSliceFlag_Loop;
        self
    }

    /// Stops whatever slice is playing when this one starts
    pub fn interrupting(mut self) -> Self {
        self.flags |= AUScheduledAudioSliceFlags::ScheduledAudioSliceFlag_Interrupt;
        self
    }

    /// Stops whatever slice is playing once it gets to the end of its loop
    pub fn interrupting_at_loop(mut self) -> Self {
        self.flags |= AUScheduledAudioSliceFlags::ScheduledAudioSliceFlag_InterruptAtLoop;
        self
    }

    /// Calls `completion` once the slice has played, or couldn't be
    ///
    /// It runs on the render thread, so it mustn't block or allocate
    pub fn on_completion(mut self, completion: impl Fn() + Send + Sync + 'static) -> Self {
        self.completion = Some(Box::new(completion));
        self
    }
}

/// What a slice points to while it's scheduled
struct SliceState {
    /// The samples, which `_buffers` points into
    channels: Vec<Vec<f32>>,
    _buffers: BufferList,
    completion: Option<SliceCompletion>,
    /// Set once the unit has no more use for the slice
    done: Finished,
}

// The samples and buffer list are only touched by the unit, and only read
unsafe impl Send for SliceState {}
unsafe impl Sync for SliceState {}

impl KeepAlive for SliceState {
    /// Refuses a unit whose format would have it read past the samples
    fn attach(&self, unit: &AudioUnit) -> Result<(), CoreAudioError> {
        let format = unit.raw_format(kAudioUnitScope_Output, 0)?;
        if is_deinterleaved_f32(&format) && format.mChannelsPerFrame as usize == self.channels.len()
        {
            Ok(())
        } else {
            Err(CoreAudioError::from_error_kind(
                ErrorKind::UnsupportedFormat,
            ))
        }
    }

    fn finished(&self) -> bool {
        self.done.is_past()
    }
}

/// Whether a format is 32-bit float with each channel in its own buffer
pub(super) fn is_deinterleaved_f32(format: &AudioStreamBasicDescription) -> bool {
    let flags: AudioFormatFlags = kAudioFormatFlagIsFloat | kAudioFormatFlagIsNonInterleaved;
    format.mFormatID == kAudioFormatLinearPCM
        && format.mFormatFlags & flags == flags
        && format.mBitsPerChannel == 32
        && format.mBytesPerFrame as usize == size_of::<f32>()
}

/// Serialises a [`ScheduledAudioSlice`] as CoreAudio's structure of the same
/// name
pub(crate) fn encode_scheduled_audio_slice(value: ScheduledAudioSlice) -> Qualifier {
    let mut channels = value.channels;
    let frames = channels.iter().map(Vec::len).min().unwrap_or(0);

    let mut buffers = BufferList::with_capacity(channels.len());
    let list = buffers.fill(channels.iter_mut().map(|channel| AudioBuffer {
        mNumberChannels: 1,
        mDataByteSize: (frames * size_of::<f32>()) as u32,
        mData: channel.as_mut_ptr().cast(),
    }));

    let state = Arc::new(SliceState {
        channels,
        _buffers: buffers,
        completion: value.completion,
        done: Finished::default(),
    });

    let raw = RawSlice {
        time: value.time.into_raw(),
        completion: Some(slice_completed),
        user_data: Arc::as_ptr(&state) as *mut c_void,
        flags: value.flags,
        reserved: 0,
        internal: null_mut(),
        frames: frames as u32,
        buffers: list.as_ptr(),
    };
    Qualifier::owned_by(struct_bytes(raw), state)
}

/// Called by the unit when a slice is done with
unsafe extern "C-unwind" fn slice_completed(user_data: *mut c_void, _slice: *mut RawSlice) {
    let state = unsafe { &*(user_data as *const SliceState) };

    if let Some(completion) = &state.completion {
        completion();
    }

    state.done.mark();
}

// ---- Scheduled file region ------------

/// CoreAudio's `ScheduledAudioFileRegion`, which the bindings leave out
#[repr(C)]
struct RawRegion {
    time: AudioTimeStamp,
    completion: Option<unsafe extern "C-unwind" fn(*mut c_void, *mut RawRegion, OSStatus)>,
    user_data: *mut c_void,
    file: AudioFileID,
    loop_count: u32,
    start_frame: i64,
    frames: u32,
}

/// Called when a region is done, with any error that stopped it
type RegionCompletion = Box<dyn Fn(Result<(), CoreAudioError>) + Send + Sync>;

/// A part of an audio file for a file player to play at a certain time
///
/// Write the file to [`FILE_PLAYER_FILE_IDS`](crate::FILE_PLAYER_FILE_IDS)
/// first, then this to [`FILE_PLAYER_FILE_REGION`](crate::FILE_PLAYER_FILE_REGION)
///
/// The unit keeps the file open until the unit is dropped
pub struct ScheduledFileRegion {
    /// When to start playing, counted from the player's start time
    /// Only the sample time matters
    pub time: Time,
    /// The file to play
    pub file: AudioFile,
    /// How many times to repeat the region, where `0` plays it once
    pub loop_count: u32,
    /// The first frame of the file to play
    pub start_frame: i64,
    /// The number of frames to play
    pub frames: u32,
    completion: Option<RegionCompletion>,
}

impl ScheduledFileRegion {
    /// Plays `frames` frames of `file` once, from its start, at the player's
    /// start time
    pub fn new(file: AudioFile, frames: u32) -> Self {
        Self {
            time: Time::from_sample_time(0.0),
            file,
            loop_count: 0,
            start_frame: 0,
            frames,
            completion: None,
        }
    }

    /// Calls `completion` once the player is done with the region, with any
    /// error that stopped it
    ///
    /// The player may call it again as it's dropped
    pub fn on_completion(
        mut self,
        completion: impl Fn(Result<(), CoreAudioError>) + Send + Sync + 'static,
    ) -> Self {
        self.completion = Some(Box::new(completion));
        self
    }
}

/// Serialises a [`ScheduledFileRegion`] as a `ScheduledAudioFileRegion`
pub(crate) fn encode_scheduled_file_region(value: ScheduledFileRegion) -> Qualifier {
    let completion = value.completion.map(Box::new);

    let raw = RawRegion {
        time: value.time.into_raw(),
        completion: completion.as_ref().map(|_| region_completed as _),
        user_data: completion.as_deref().map_or(null_mut(), |completion| {
            completion as *const RegionCompletion as *mut c_void
        }),
        file: value.file.id(),
        loop_count: value.loop_count,
        start_frame: value.start_frame,
        frames: value.frames,
    };
    Qualifier::holding_for_life(struct_bytes(raw), (value.file, completion))
}

/// Called by the unit when a region is done with
unsafe extern "C-unwind" fn region_completed(
    user_data: *mut c_void,
    _region: *mut RawRegion,
    result: OSStatus,
) {
    let completion = unsafe { &*(user_data as *const RegionCompletion) };
    completion(result.check());
}
