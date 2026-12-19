//! Stream formats: sample encodings, format IDs/flags and stream descriptions

use super::SampleRateRange;
use crate::raw::{FromRaw, IntoRaw};
use objc2_core_audio::AudioStreamRangedDescription;
use objc2_core_audio_types::{
    AudioStreamBasicDescription, kAudioFormatAC3, kAudioFormatAES3, kAudioFormatALaw,
    kAudioFormatAMR, kAudioFormatAMR_WB, kAudioFormatAPAC, kAudioFormatAppleLossless,
    kAudioFormatEnhancedAC3, kAudioFormatFlagIsBigEndian, kAudioFormatFlagIsFloat,
    kAudioFormatFlagIsNonInterleaved, kAudioFormatFlagIsNonMixable, kAudioFormatFlagIsPacked,
    kAudioFormatFlagIsSignedInteger, kAudioFormatLinearPCM, kAudioFormatMPEG4AAC,
    kAudioFormatMPEG4AAC_ELD, kAudioFormatMPEG4AAC_ELD_SBR, kAudioFormatMPEG4AAC_ELD_V2,
    kAudioFormatMPEG4AAC_HE, kAudioFormatMPEG4AAC_HE_V2, kAudioFormatMPEG4AAC_LD,
    kAudioFormatMPEG4AAC_Spatial, kAudioFormatMPEGLayer3, kAudioFormatOpus,
};

/// Maximum value for a 20-bit signed integer sample
const I20_MAX: i32 = 2i32.pow(20 - 1) - 1;

/// Maximum value for a 24-bit signed integer sample
const I24_MAX: i32 = 2i32.pow(24 - 1) - 1;

/// Numeric encoding of audio samples
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SampleEncoding {
    /// IEEE 754 floating-point
    Float,
    /// Two's-complement signed integer
    SignedInt,
    /// Unsigned integer (offset binary)
    UnSignedInt,
}

/// The concrete bit layout of an audio sample
///
/// Constructed from a `bits_per_channel` value and a [`SampleEncoding`]
/// Used by [`SampleFormat::resample`] to scale a normalised `f32` value into
/// the target numeric type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SampleFormat {
    // Unsigned
    /// 8-bit unsigned integer
    U8,
    /// 16-bit unsigned integer
    U16,
    /// 32-bit unsigned integer
    U32,
    // Signed
    /// 8-bit signed integer
    I8,
    /// 16-bit signed integer
    I16,
    /// 20-bit signed integer (packed into a larger word by the driver)
    I20,
    /// 24-bit signed integer
    I24,
    /// 32-bit signed integer
    I32,
    /// 64-bit signed integer
    I64,
    // Floating point
    /// 32-bit IEEE 754 float
    F32,
    /// 64-bit IEEE 754 float
    F64,
}

impl SampleFormat {
    /// Constructs a `SampleFormat` from a bit depth and encoding, returning
    /// `None` for combinations that have no known mapping
    fn from(bits_per_channel: u32, encoding: SampleEncoding) -> Option<Self> {
        match (encoding, bits_per_channel) {
            (SampleEncoding::UnSignedInt, 8) => Some(SampleFormat::U8),
            (SampleEncoding::UnSignedInt, 16) => Some(SampleFormat::U16),
            (SampleEncoding::UnSignedInt, 32) => Some(SampleFormat::U32),
            (SampleEncoding::SignedInt, 8) => Some(SampleFormat::I8),
            (SampleEncoding::SignedInt, 16) => Some(SampleFormat::I16),
            (SampleEncoding::SignedInt, 20) => Some(SampleFormat::I20),
            (SampleEncoding::SignedInt, 24) => Some(SampleFormat::I24),
            (SampleEncoding::SignedInt, 32) => Some(SampleFormat::I32),
            (SampleEncoding::SignedInt, 64) => Some(SampleFormat::I64),
            (SampleEncoding::Float, 32) => Some(SampleFormat::F32),
            (SampleEncoding::Float, 64) => Some(SampleFormat::F64),
            _ => None,
        }
    }

    /// ## Deprecated
    ///
    /// Convert normalized f32 samples (`[-1.0, 1.0]`) into this format, writing
    /// raw little-endian bytes into `dst`
    /// `self` picks the output type — not the caller — so it can't silently
    /// degrade to f32 like `resample::<T>` did
    ///
    /// `dst.len()` must be `src.len() * self.bytes_per_sample()`
    #[deprecated = "Will no longer be updating this function"]
    pub fn resample(&self, src: &[f32], dst: &mut [u8]) {
        match self {
            SampleFormat::F32 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(4)) {
                    d.copy_from_slice(&s.to_le_bytes());
                }
            }
            SampleFormat::F64 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(8)) {
                    d.copy_from_slice(&(*s as f64).to_le_bytes());
                }
            }
            SampleFormat::I8 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(1)) {
                    d[0] = (s.clamp(-1.0, 1.0) as f64 * i8::MAX as f64).round() as i8 as u8;
                }
            }
            SampleFormat::I16 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(2)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * i16::MAX as f64).round() as i16;
                    d.copy_from_slice(&v.to_le_bytes());
                }
            }
            SampleFormat::I20 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(3)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * I20_MAX as f64).round() as i32;
                    d.copy_from_slice(&v.to_le_bytes()[..3]); // packing: CONFIRM
                }
            }
            SampleFormat::I24 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(3)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * I24_MAX as f64).round() as i32;
                    d.copy_from_slice(&v.to_le_bytes()[..3]); // packing: CONFIRM
                }
            }
            SampleFormat::I32 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(4)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * i32::MAX as f64).round() as i32;
                    d.copy_from_slice(&v.to_le_bytes());
                }
            }
            SampleFormat::I64 => {
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(8)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * i64::MAX as f64).round() as i64;
                    d.copy_from_slice(&v.to_le_bytes());
                }
            }
            SampleFormat::U8 => {
                let mid = (u8::MAX as f64 + 1.0) / 2.0;
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(1)) {
                    d[0] = (s.clamp(-1.0, 1.0) as f64 * (mid - 1.0) + mid).round() as u8;
                }
            }
            SampleFormat::U16 => {
                let mid = (u16::MAX as f64 + 1.0) / 2.0;
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(2)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * (mid - 1.0) + mid).round() as u16;
                    d.copy_from_slice(&v.to_le_bytes());
                }
            }
            SampleFormat::U32 => {
                let mid = (u32::MAX as f64 + 1.0) / 2.0;
                for (s, d) in src.iter().zip(dst.chunks_exact_mut(4)) {
                    let v = (s.clamp(-1.0, 1.0) as f64 * (mid - 1.0) + mid).round() as u32;
                    d.copy_from_slice(&v.to_le_bytes());
                }
            }
        }
    }
}

/// MPEG-4 AAC sub-format variant
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AACFormat {
    /// Standard MPEG-4 AAC (LC profile)
    Standard,
    /// AAC Enhanced Low Delay
    ELD,
    /// AAC Enhanced Low Delay v2
    ELDv2,
    /// AAC Enhanced Low Delay with Spectral Band Replication
    ELDSBR,
    /// AAC High Efficiency (HE-AAC v1, with SBR)
    HE,
    /// AAC High Efficiency v2 (HE-AAC v2, with SBR + PS)
    HEv2,
    /// AAC Low Delay
    LD,
    /// AAC Spatial Audio (Apple-specific spatial variant)
    Spatial,
}

/// Audio codec or compression format identifier
///
/// Maps to the `mFormatID` field of `AudioStreamBasicDescription`
/// Implements `From<u32>` and `Into<u32>` to round-trip through the CoreAudio
/// four-char code representation
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum FormatId {
    /// Uncompressed linear PCM
    LinearPCM,
    /// MPEG-4 AAC in one of several sub-formats
    AAC(AACFormat),
    /// Apple Lossless Audio Codec
    ALAC,
    /// Dolby AC-3
    AC3,
    /// Apple Positional Audio Codec (spatial audio)
    APAC,
    /// AES3 / S/PDIF digital audio
    AES3,
    /// ITU-T G.711 A-law companding
    ALaw,
    /// Adaptive Multi-Rate (GSM narrowband)
    AMR,
    /// Adaptive Multi-Rate Wideband
    AMRWB,
    /// Dolby Digital Plus (Enhanced AC-3)
    EnhancedAC3,
    /// Opus interactive audio codec
    Opus,
    /// MPEG-1 Layer III (MP3)
    MP3,
    /// An unrecognised format; contains the raw four-char code as a `u32`
    Unknown(u32),
}

impl From<u32> for FormatId {
    #[allow(non_upper_case_globals)]
    fn from(value: u32) -> Self {
        match value {
            kAudioFormatLinearPCM => Self::LinearPCM,
            kAudioFormatMPEG4AAC => Self::AAC(AACFormat::Standard),
            kAudioFormatMPEG4AAC_ELD => Self::AAC(AACFormat::ELD),
            kAudioFormatMPEG4AAC_ELD_SBR => Self::AAC(AACFormat::ELDSBR),
            kAudioFormatMPEG4AAC_ELD_V2 => Self::AAC(AACFormat::ELDv2),
            kAudioFormatMPEG4AAC_HE => Self::AAC(AACFormat::HE),
            kAudioFormatMPEG4AAC_HE_V2 => Self::AAC(AACFormat::HEv2),
            kAudioFormatMPEG4AAC_LD => Self::AAC(AACFormat::LD),
            kAudioFormatMPEG4AAC_Spatial => Self::AAC(AACFormat::Spatial),
            kAudioFormatAppleLossless => Self::ALAC,
            kAudioFormatAC3 => Self::AC3,
            kAudioFormatAPAC => Self::APAC,
            kAudioFormatAES3 => Self::AES3,
            kAudioFormatALaw => Self::ALaw,
            kAudioFormatAMR => Self::AMR,
            kAudioFormatAMR_WB => Self::AMRWB,
            kAudioFormatEnhancedAC3 => Self::EnhancedAC3,
            kAudioFormatOpus => Self::Opus,
            kAudioFormatMPEGLayer3 => Self::MP3,
            _ => Self::Unknown(value),
        }
    }
}

impl From<FormatId> for u32 {
    fn from(val: FormatId) -> Self {
        match val {
            FormatId::LinearPCM => kAudioFormatLinearPCM,
            FormatId::AAC(aacformat) => match aacformat {
                AACFormat::Standard => kAudioFormatMPEG4AAC,
                AACFormat::ELD => kAudioFormatMPEG4AAC_ELD,
                AACFormat::ELDv2 => kAudioFormatMPEG4AAC_ELD_V2,
                AACFormat::ELDSBR => kAudioFormatMPEG4AAC_ELD_SBR,
                AACFormat::HE => kAudioFormatMPEG4AAC_HE,
                AACFormat::HEv2 => kAudioFormatMPEG4AAC_HE_V2,
                AACFormat::LD => kAudioFormatMPEG4AAC_LD,
                AACFormat::Spatial => kAudioFormatMPEG4AAC_Spatial,
            },
            FormatId::ALAC => kAudioFormatAppleLossless,
            FormatId::AC3 => kAudioFormatAC3,
            FormatId::APAC => kAudioFormatAPAC,
            FormatId::AES3 => kAudioFormatAES3,
            FormatId::ALaw => kAudioFormatALaw,
            FormatId::AMR => kAudioFormatAMR,
            FormatId::AMRWB => kAudioFormatAMR_WB,
            FormatId::EnhancedAC3 => kAudioFormatEnhancedAC3,
            FormatId::Opus => kAudioFormatOpus,
            FormatId::MP3 => kAudioFormatMPEGLayer3,
            FormatId::Unknown(value) => value,
        }
    }
}

/// Decoded `mFormatFlags` from an `AudioStreamBasicDescription`
///
/// The raw CoreAudio flags field is a bitmask; this struct breaks it out into
/// named boolean fields for easier inspection
#[derive(Debug, Clone, Copy)]
pub struct FormatFlags {
    /// Whether samples are float, signed integer, or unsigned integer
    encoding: SampleEncoding,
    /// Whether multi-byte samples are stored big-endian
    is_big_endian: bool,
    /// Whether samples fill all bits of their container with no padding
    is_packed: bool,
    /// Whether channel data is interleaved within each buffer
    is_interleaved: bool,
    /// Whether mixing this stream with others is prohibited
    is_non_mixable: bool,
}

impl From<u32> for FormatFlags {
    fn from(value: u32) -> Self {
        let encoding = if value & kAudioFormatFlagIsFloat != 0 {
            SampleEncoding::Float
        } else if value & kAudioFormatFlagIsSignedInteger != 0 {
            SampleEncoding::SignedInt
        } else {
            SampleEncoding::UnSignedInt
        };

        Self {
            encoding,
            is_big_endian: value & kAudioFormatFlagIsBigEndian != 0,
            is_packed: value & kAudioFormatFlagIsPacked != 0,
            is_interleaved: value & kAudioFormatFlagIsNonInterleaved == 0,
            is_non_mixable: value & kAudioFormatFlagIsNonMixable != 0,
        }
    }
}

impl From<FormatFlags> for u32 {
    fn from(val: FormatFlags) -> Self {
        let mut result = 0u32;

        match val.encoding {
            SampleEncoding::Float => result |= kAudioFormatFlagIsFloat,
            SampleEncoding::SignedInt => result |= kAudioFormatFlagIsSignedInteger,
            SampleEncoding::UnSignedInt => (),
        }

        if val.is_big_endian {
            result |= kAudioFormatFlagIsBigEndian
        }
        if val.is_packed {
            result |= kAudioFormatFlagIsPacked
        }
        if !val.is_interleaved {
            result |= kAudioFormatFlagIsNonInterleaved
        }
        if val.is_non_mixable {
            result |= kAudioFormatFlagIsNonMixable
        }

        result
    }
}

impl FormatFlags {
    /// Flags from the sample encoding, and whether samples are big-endian,
    /// packed, interleaved, and unmixable
    pub fn new(
        encoding: SampleEncoding,
        is_big_endian: bool,
        is_packed: bool,
        is_interleaved: bool,
        is_non_mixable: bool,
    ) -> Self {
        Self {
            encoding,
            is_big_endian,
            is_packed,
            is_interleaved,
            is_non_mixable,
        }
    }

    /// The numeric encoding of each sample
    pub fn encoding(&self) -> SampleEncoding {
        self.encoding
    }

    /// `true` if multi-byte samples are stored in big-endian byte order
    pub fn is_big_endian(&self) -> bool {
        self.is_big_endian
    }

    /// `true` if sample bits fill their container word with no padding
    pub fn is_packed(&self) -> bool {
        self.is_packed
    }

    /// `true` if channel data is interleaved within a single buffer
    pub fn is_interleaved(&self) -> bool {
        self.is_interleaved
    }

    /// `true` if this stream cannot be mixed with others by the HAL
    pub fn is_non_mixable(&self) -> bool {
        self.is_non_mixable
    }

    /// Sets the numeric encoding of each sample
    pub fn set_encoding(&mut self, encoding: SampleEncoding) {
        self.encoding = encoding;
    }

    /// Sets whether multi-byte samples are stored in big-endian byte order
    pub fn set_big_endian(&mut self, is_big_endian: bool) {
        self.is_big_endian = is_big_endian;
    }

    /// Sets whether sample bits fill their container word with no padding
    pub fn set_packed(&mut self, is_packed: bool) {
        self.is_packed = is_packed;
    }

    /// Sets whether channel data is interleaved within a single buffer
    pub fn set_interleaved(&mut self, is_interleaved: bool) {
        self.is_interleaved = is_interleaved;
    }

    /// Sets whether this stream is prohibited from being mixed with others by
    /// the HAL
    pub fn set_non_mixable(&mut self, is_non_mixable: bool) {
        self.is_non_mixable = is_non_mixable;
    }
}

/// A Rust-friendly view of `AudioStreamBasicDescription`
///
/// Describes the complete audio format of a stream: sample rate, codec,
/// channel count, bit depth, and layout
/// Obtain one via
/// [`STREAM_VIRTUAL_FORMAT`](crate::STREAM_VIRTUAL_FORMAT) or
/// [`STREAM_PHYSICAL_FORMAT`](crate::STREAM_PHYSICAL_FORMAT)
///
/// ## Terminology
///
/// - **Sample** — a single amplitude value for a single channel at a single
///   point in time
/// - **Frame** — one sample per channel, all captured at the same instant
///   This is the fundamental unit of audio time: advancing by one frame
///   advances playback or recording by `1 / sample_rate` seconds
/// - **Packet** — the smallest indivisible chunk of compressed data
///   For uncompressed PCM, one packet always equals one frame
///   (`frames_per_packet == 1`)
///   For compressed formats such as AAC, one packet typically contains 1024 or
///   more frames
///
/// ## Relationship to [`AudioBuffer`](crate::AudioBuffer)
///
/// Each [`AudioBuffer`](crate::AudioBuffer) delivered to an `IOProc` callback
/// represents one I/O cycle's worth of PCM audio
/// Its fields map directly onto this description:
///
/// - `frame_count` — the number of frames in the cycle; equals
///   `DEVICE_BUFFER_FRAME_SIZE` under normal conditions
/// - `channels` — matches `channels_per_frame`
/// - `data.len()` — for **interleaved** buffers (`is_interleaved == true`):
///   `frame_count * channels_per_frame` elements
///   For **non-interleaved** buffers, each buffer covers a single channel and
///   contains `frame_count` elements, with one `AudioBuffer` per channel in the
///   slice
///
/// `IOProc` always delivers PCM, so `bytes_per_packet`, `frames_per_packet`,
/// and `bytes_per_frame` reflect the uncompressed layout
/// The HAL performs any necessary decompression before handing data to the
/// callback
#[derive(Debug, Clone, Copy)]
pub struct StreamDescription {
    /// Sample rate in Hz (e.g. `44100.0` or `48000.0`)
    sample_rate: f64,
    /// Codec or compression scheme
    format_id: FormatId,
    /// Decoded format flags describing byte order, packing, and interleaving
    flags: FormatFlags,
    /// Concrete sample format derived from `bits_per_channel` and encoding,
    /// or `None` for compressed formats where bit depth is not meaningful
    sample_format: Option<SampleFormat>,
    /// Bytes in one packet
    /// For PCM equals `bytes_per_frame`; for compressed formats equals the
    /// encoded size of one packet (which spans `frames_per_packet` frames)
    /// Zero if the packet size is variable
    bytes_per_packet: u32,
    /// Frames per packet
    /// Always `1` for uncompressed PCM
    /// For compressed formats this is the number of frames encoded into each
    /// packet — e.g. `1024` for AAC-LC
    frames_per_packet: u32,
    /// Bytes in one frame: `(bits_per_channel / 8) * channels_per_frame` for
    /// packed PCM
    /// Zero for compressed formats where frames are not independently
    /// addressable
    bytes_per_frame: u32,
    /// Number of channels per frame
    /// Matches `AudioBuffer::channels` for the corresponding interleaved
    /// buffer, or the total channel count across all non-interleaved buffers in
    /// an I/O cycle
    channels_per_frame: u32,
    /// Valid audio bits per channel
    /// May be less than the container word size — for example, 20-bit audio
    /// packed into a 32-bit word has `bits_per_channel == 20` and
    /// `bytes_per_frame == 4 * channels`
    bits_per_channel: u32,
    /// Reserved; always zero
    reserved: u32,
}

impl FromRaw<AudioStreamBasicDescription> for StreamDescription {
    fn from_raw(value: AudioStreamBasicDescription) -> Self {
        let format_id = FormatId::from(value.mFormatID);
        let flags = FormatFlags::from(value.mFormatFlags);
        let sample_format = SampleFormat::from(value.mBitsPerChannel, flags.encoding);

        Self {
            sample_rate: value.mSampleRate,
            format_id,
            flags,
            sample_format,
            bytes_per_packet: value.mBytesPerPacket,
            frames_per_packet: value.mFramesPerPacket,
            bytes_per_frame: value.mBytesPerFrame,
            channels_per_frame: value.mChannelsPerFrame,
            bits_per_channel: value.mBitsPerChannel,
            reserved: value.mReserved,
        }
    }
}

impl IntoRaw<AudioStreamBasicDescription> for StreamDescription {
    fn into_raw(self) -> AudioStreamBasicDescription {
        AudioStreamBasicDescription {
            mSampleRate: self.sample_rate,
            mFormatID: self.format_id.into(),
            mFormatFlags: self.flags.into(),
            mBytesPerPacket: self.bytes_per_packet,
            mFramesPerPacket: self.frames_per_packet,
            mBytesPerFrame: self.bytes_per_frame,
            mChannelsPerFrame: self.channels_per_frame,
            mBitsPerChannel: self.bits_per_channel,
            mReserved: self.reserved,
        }
    }
}

impl StreamDescription {
    /// A description from each field of an `AudioStreamBasicDescription`
    ///
    /// The [`sample_format`](Self::sample_format) is worked out from
    /// `bits_per_channel` and the flags' encoding
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sample_rate: f64,
        format_id: FormatId,
        flags: FormatFlags,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels_per_frame: u32,
        bits_per_channel: u32,
    ) -> Self {
        Self {
            sample_rate,
            format_id,
            flags,
            sample_format: SampleFormat::from(bits_per_channel, flags.encoding),
            bytes_per_packet,
            frames_per_packet,
            bytes_per_frame,
            channels_per_frame,
            bits_per_channel,
            reserved: 0,
        }
    }

    /// Sample rate in Hz
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// Codec or compression scheme
    pub fn format_id(&self) -> FormatId {
        self.format_id
    }

    /// Decoded format flags
    pub fn flags(&self) -> FormatFlags {
        self.flags
    }

    /// Concrete sample format, or `None` for compressed audio
    pub fn sample_format(&self) -> Option<SampleFormat> {
        self.sample_format
    }

    /// Bytes per compressed packet (equals `bytes_per_frame` for PCM)
    pub fn bytes_per_packet(&self) -> u32 {
        self.bytes_per_packet
    }

    /// Frames per compressed packet (always `1` for PCM)
    pub fn frames_per_packet(&self) -> u32 {
        self.frames_per_packet
    }

    /// Bytes in one audio frame (one sample per channel)
    pub fn bytes_per_frame(&self) -> u32 {
        self.bytes_per_frame
    }

    /// Number of channels per frame
    pub fn channels_per_frame(&self) -> u32 {
        self.channels_per_frame
    }

    /// Valid audio bits per channel, which may be less than the container
    /// word size
    pub fn bits_per_channel(&self) -> u32 {
        self.bits_per_channel
    }

    /// Sets the sample rate in Hz
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
    }

    /// Sets the codec or compression scheme
    pub fn set_format_id(&mut self, format_id: FormatId) {
        self.format_id = format_id;
    }

    /// Sets the format flags
    ///
    /// Also updates the [`sample_format`](Self::sample_format), which depends
    /// on the flags' encoding
    pub fn set_flags(&mut self, flags: FormatFlags) {
        self.flags = flags;
        self.sample_format = SampleFormat::from(self.bits_per_channel, flags.encoding);
    }

    /// Sets the bytes per compressed packet (equals `bytes_per_frame` for PCM)
    pub fn set_bytes_per_packet(&mut self, bytes_per_packet: u32) {
        self.bytes_per_packet = bytes_per_packet;
    }

    /// Sets the frames per compressed packet (always `1` for PCM)
    pub fn set_frames_per_packet(&mut self, frames_per_packet: u32) {
        self.frames_per_packet = frames_per_packet;
    }

    /// Sets the bytes in one audio frame
    pub fn set_bytes_per_frame(&mut self, bytes_per_frame: u32) {
        self.bytes_per_frame = bytes_per_frame;
    }

    /// Sets the number of channels per frame
    pub fn set_channels_per_frame(&mut self, channels_per_frame: u32) {
        self.channels_per_frame = channels_per_frame;
    }

    /// Sets the valid audio bits per channel
    ///
    /// Also updates the [`sample_format`](Self::sample_format), which depends
    /// on the bit depth
    pub fn set_bits_per_channel(&mut self, bits_per_channel: u32) {
        self.bits_per_channel = bits_per_channel;
        self.sample_format = SampleFormat::from(bits_per_channel, self.flags.encoding);
    }
}

/// A [`StreamDescription`] paired with the sample rate range it supports
///
/// Used by `STREAM_AVAILABLE_VIRTUAL_FORMATS` and
/// `STREAM_AVAILABLE_PHYSICAL_FORMATS` to describe each format the stream can
/// operate in
///
/// Essentially just a `StreamDescription` but with a `SampleRateRange`
#[derive(Debug)]
pub struct StreamRangedDescription {
    /// The audio format parameters for this entry
    stream_description: StreamDescription,
    /// The range of sample rates valid for this format
    sample_rate_range: SampleRateRange,
}

impl FromRaw<AudioStreamRangedDescription> for StreamRangedDescription {
    fn from_raw(value: AudioStreamRangedDescription) -> Self {
        Self {
            stream_description: StreamDescription::from_raw(value.mFormat),
            sample_rate_range: SampleRateRange::from_raw(value.mSampleRateRange),
        }
    }
}

impl IntoRaw<AudioStreamRangedDescription> for StreamRangedDescription {
    fn into_raw(self) -> AudioStreamRangedDescription {
        AudioStreamRangedDescription {
            mFormat: self.stream_description.into_raw(),
            mSampleRateRange: self.sample_rate_range.into_raw(),
        }
    }
}

impl StreamRangedDescription {
    /// The audio format description
    pub fn stream_description(&self) -> StreamDescription {
        self.stream_description
    }

    /// The sample rate range supported for this format
    pub fn sample_rate_range(&self) -> SampleRateRange {
        self.sample_rate_range
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 48 kHz stereo interleaved 32-bit float PCM
    fn float_stereo() -> StreamDescription {
        let flags = FormatFlags::new(SampleEncoding::Float, false, true, true, false);
        StreamDescription::new(48000.0, FormatId::LinearPCM, flags, 8, 1, 8, 2, 32)
    }

    /// A built description survives the trip through `AudioStreamBasicDescription`
    #[test]
    fn stream_description_round_trips() {
        let description = float_stereo();
        assert_eq!(description.sample_format(), Some(SampleFormat::F32));

        let raw: AudioStreamBasicDescription = description.into_raw();
        assert_eq!(raw.mFormatID, kAudioFormatLinearPCM);
        assert_eq!(
            raw.mFormatFlags,
            kAudioFormatFlagIsFloat | kAudioFormatFlagIsPacked
        );
        assert_eq!(raw.mChannelsPerFrame, 2);
        assert_eq!(raw.mReserved, 0);

        let back = StreamDescription::from_raw(raw);
        assert_eq!(back.sample_rate(), 48000.0);
        assert_eq!(back.bits_per_channel(), 32);
        assert_eq!(back.sample_format(), Some(SampleFormat::F32));
    }

    /// Changing the bit depth or encoding keeps the sample format in step
    #[test]
    fn setters_update_sample_format() {
        let mut description = float_stereo();

        description.set_bits_per_channel(64);
        assert_eq!(description.sample_format(), Some(SampleFormat::F64));

        let mut flags = description.flags();
        flags.set_encoding(SampleEncoding::SignedInt);
        flags.set_interleaved(false);
        description.set_flags(flags);
        assert_eq!(description.sample_format(), Some(SampleFormat::I64));
        assert!(!description.flags().is_interleaved());

        description.set_bits_per_channel(12);
        assert_eq!(description.sample_format(), None);
    }
}
