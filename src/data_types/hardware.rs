//! Types for less common HAL properties: translations, transfer functions,
//! stream usage and property addresses

use crate::{
    Scope,
    io_proc::IOProc,
    raw::{FromRaw, IntoRaw},
};
use objc2_core_audio::{AudioLevelControlTransferFunction, AudioObjectPropertyAddress};
use objc2_core_audio_types::AudioValueRange;
use std::ops::RangeInclusive;

/// The number CoreAudio knows an object by, which `AudioObject::from` takes
pub type AudioObjectID = u32;

// ---- Structs ------------

/// A value CoreAudio converts into another, such as an ID into a name
///
/// Make one with [`new`](Self::new), pass it to `translate` along with a
/// property like
/// [`DEVICE_OUTPUT_DATA_SOURCE_NAME`](crate::DEVICE_OUTPUT_DATA_SOURCE_NAME),
/// and take the result from the one that comes back
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueTranslation<I, O> {
    input: I,
    output: Option<O>,
}

impl<I, O> ValueTranslation<I, O> {
    /// A translation of `input` that hasn't been done yet
    pub fn new(input: I) -> Self {
        Self {
            input,
            output: None,
        }
    }

    /// A translation CoreAudio has answered
    pub(crate) fn translated(input: I, output: Option<O>) -> Self {
        Self { input, output }
    }

    /// The value to translate
    pub fn input(&self) -> &I {
        &self.input
    }

    /// What CoreAudio translated the input to
    ///
    /// `None` before the translation is done, or if CoreAudio had no answer
    pub fn output(&self) -> Option<&O> {
        self.output.as_ref()
    }

    /// Takes what CoreAudio translated the input to, like
    /// [`output`](Self::output)
    pub fn into_output(self) -> Option<O> {
        self.output
    }
}

impl<I, O> From<I> for ValueTranslation<I, O> {
    fn from(value: I) -> Self {
        Self::new(value)
    }
}

/// The address of a property: which property it is, and where on the object
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

impl PropertyAddress {
    /// The four-character code saying which property it is
    pub fn selector(&self) -> u32 {
        self.selector
    }

    /// The scope the property is on, or `None` for one this crate doesn't know,
    /// such as the wildcard
    pub fn scope(&self) -> Option<Scope> {
        Scope::from_property_scope(self.scope)
    }

    /// The four-character code of the scope the property is on
    pub fn raw_scope(&self) -> u32 {
        self.scope
    }

    /// The element the property is on, where `0` is the main element
    pub fn element(&self) -> u32 {
        self.element
    }
}

impl FromRaw<AudioObjectPropertyAddress> for PropertyAddress {
    fn from_raw(value: AudioObjectPropertyAddress) -> Self {
        Self {
            selector: value.mSelector,
            scope: value.mScope,
            element: value.mElement,
        }
    }
}

impl IntoRaw<AudioObjectPropertyAddress> for PropertyAddress {
    fn into_raw(self) -> AudioObjectPropertyAddress {
        AudioObjectPropertyAddress {
            mSelector: self.selector,
            mScope: self.scope,
            mElement: self.element,
        }
    }
}

/// Which of a device's streams an [`IOProc`] uses
///
/// A stream that's turned off reaches the IO proc as an empty buffer, which
/// saves the HAL the work of filling or mixing it
///
/// It has to name the IO proc even to be read, so read it with `translate`
/// rather than `get_property`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IOProcStreamUsage {
    /// The address of the IO proc, which CoreAudio only compares
    proc: usize,
    streams: Vec<bool>,
}

impl IOProcStreamUsage {
    /// The usage of every stream on one side of the device, in stream order
    ///
    /// `streams` needs a value for every stream the device has in that scope
    /// When reading, only their number matters
    pub fn new(proc: &IOProc, streams: Vec<bool>) -> Self {
        Self {
            proc: proc.address(),
            streams,
        }
    }

    /// What CoreAudio answered
    pub(crate) fn from_raw(proc: usize, streams: Vec<bool>) -> Self {
        Self { proc, streams }
    }

    /// The address of the IO proc
    pub(crate) fn proc(&self) -> usize {
        self.proc
    }

    /// Whether each stream is used, in stream order
    pub fn streams(&self) -> &[bool] {
        &self.streams
    }
}

/// The range of buffer sizes a device supports, in bytes
///
/// Both ends of the range are inclusive
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferByteSizeRange {
    min: u32,
    max: u32,
}

impl BufferByteSizeRange {
    /// The smallest supported buffer size in bytes
    pub fn min(&self) -> u32 {
        self.min
    }

    /// The largest supported buffer size in bytes
    pub fn max(&self) -> u32 {
        self.max
    }
}

impl FromRaw<AudioValueRange> for BufferByteSizeRange {
    fn from_raw(value: AudioValueRange) -> Self {
        Self {
            min: value.mMinimum as u32,
            max: value.mMaximum as u32,
        }
    }
}

impl IntoRaw<AudioValueRange> for BufferByteSizeRange {
    fn into_raw(self) -> AudioValueRange {
        AudioValueRange {
            mMinimum: self.min as f64,
            mMaximum: self.max as f64,
        }
    }
}

/// The smallest and largest value a slider control can take
///
/// Both ends of the range are inclusive
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliderRange {
    /// The smallest value
    pub min: u32,
    /// The largest value
    pub max: u32,
}

impl From<SliderRange> for RangeInclusive<u32> {
    fn from(value: SliderRange) -> Self {
        value.min..=value.max
    }
}

// ---- Enums ------------

raw_enum! {
    /// The curve between a volume in dB and its scalar value
    ///
    /// Each curve raises the scalar value to a power, so the names say which
    /// power: [`Power3Over2`](Self::Power3Over2) is an exponent of 3/2
    VolumeTransferFunction: u32 {
        /// A straight line
        Linear = AudioLevelControlTransferFunction::TranferFunctionLinear.0,
        /// An exponent of 1/3
        Power1Over3 = AudioLevelControlTransferFunction::TranferFunction1Over3.0,
        /// An exponent of 1/2
        Power1Over2 = AudioLevelControlTransferFunction::TranferFunction1Over2.0,
        /// An exponent of 3/4
        Power3Over4 = AudioLevelControlTransferFunction::TranferFunction3Over4.0,
        /// An exponent of 3/2
        Power3Over2 = AudioLevelControlTransferFunction::TranferFunction3Over2.0,
        /// An exponent of 2
        Power2 = AudioLevelControlTransferFunction::TranferFunction2Over1.0,
        /// An exponent of 3
        Power3 = AudioLevelControlTransferFunction::TranferFunction3Over1.0,
        /// An exponent of 4
        Power4 = AudioLevelControlTransferFunction::TranferFunction4Over1.0,
        /// An exponent of 5
        Power5 = AudioLevelControlTransferFunction::TranferFunction5Over1.0,
        /// An exponent of 6
        Power6 = AudioLevelControlTransferFunction::TranferFunction6Over1.0,
        /// An exponent of 7
        Power7 = AudioLevelControlTransferFunction::TranferFunction7Over1.0,
        /// An exponent of 8
        Power8 = AudioLevelControlTransferFunction::TranferFunction8Over1.0,
        /// An exponent of 9
        Power9 = AudioLevelControlTransferFunction::TranferFunction9Over1.0,
        /// An exponent of 10
        Power10 = AudioLevelControlTransferFunction::TranferFunction10Over1.0,
        /// An exponent of 11
        Power11 = AudioLevelControlTransferFunction::TranferFunction11Over1.0,
        /// An exponent of 12
        Power12 = AudioLevelControlTransferFunction::TranferFunction12Over1.0,
    }
}
