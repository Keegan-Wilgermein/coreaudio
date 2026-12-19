//! Audio Unit types that are plain data

use super::{DuckingLevel, InstrumentKind, OtherPluginFormat, ParameterUnit, Time, UnitScope};
use crate::raw::{FromRaw, IntoRaw};
use objc2_audio_toolbox::{
    AU3DMixerRenderingFlags, AUChannelInfo, AUDependentParameter, AUParameterMIDIMapping,
    AUParameterMIDIMappingFlags, AUVoiceIOOtherAudioDuckingConfiguration,
    AUVoiceIOOtherAudioDuckingLevel, AudioComponentDescription, AudioOutputUnitStartAtTimeParams,
    AudioUnitFrequencyResponseBin, AudioUnitMIDIControlMapping, AudioUnitMeterClipping,
    AudioUnitOtherPluginDesc, AudioUnitParameterHistoryInfo, AudioUnitParameterOptions,
    AudioUnitParameterValueTranslation, MixerDistanceParams as RawMixerDistanceParams,
    kAudioUnitManufacturer_Apple, kAudioUnitSubType_DefaultOutput, kAudioUnitSubType_GenericOutput,
    kAudioUnitSubType_HALOutput, kAudioUnitSubType_VoiceProcessingIO, kAudioUnitType_Output,
};
use objc2_core_audio::{
    kAudioDeviceStartTimeDontConsultDeviceFlag, kAudioDeviceStartTimeDontConsultHALFlag,
    kAudioDeviceStartTimeIsInputFlag,
};
use objc2_core_audio_types::AudioClassDescription;
use std::path::PathBuf;

// ---- Structs ------------

/// What identifies a kind of audio unit, or describes the ones to look for
///
/// Every field is a four-character code
/// When looking for components, `0` matches anything
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ComponentDescription {
    /// What the unit does, such as `aumx` for a mixer
    pub kind: u32,
    /// Which unit of that kind it is
    pub sub_kind: u32,
    /// Who made it, such as `appl` for Apple
    pub manufacturer: u32,
    /// Flags the component has, which are usually `0`
    pub flags: u32,
    /// Which of the flags have to match when looking for components
    pub flags_mask: u32,
}

impl ComponentDescription {
    /// The unit that plays to the system's default output device, and follows it
    /// when it changes
    pub const DEFAULT_OUTPUT: Self = Self::output(kAudioUnitSubType_DefaultOutput);
    /// The unit that plays to or records from any one device
    pub const HAL_OUTPUT: Self = Self::output(kAudioUnitSubType_HALOutput);
    /// The unit for voice chat, with echo cancellation
    pub const VOICE_PROCESSING: Self = Self::output(kAudioUnitSubType_VoiceProcessingIO);
    /// The unit that doesn't belong to a device, and only renders when asked to
    pub const GENERIC_OUTPUT: Self = Self::output(kAudioUnitSubType_GenericOutput);

    /// Describes a unit by its type, subtype and manufacturer, as `auval` lists
    /// them
    ///
    /// For example, `new(*b"aumx", *b"mcmx", *b"appl")` is Apple's multichannel
    /// mixer
    pub const fn new(kind: [u8; 4], sub_kind: [u8; 4], manufacturer: [u8; 4]) -> Self {
        Self {
            kind: u32::from_be_bytes(kind),
            sub_kind: u32::from_be_bytes(sub_kind),
            manufacturer: u32::from_be_bytes(manufacturer),
            flags: 0,
            flags_mask: 0,
        }
    }

    const fn output(sub_kind: u32) -> Self {
        Self {
            kind: kAudioUnitType_Output,
            sub_kind,
            manufacturer: kAudioUnitManufacturer_Apple,
            flags: 0,
            flags_mask: 0,
        }
    }
}

impl FromRaw<AudioComponentDescription> for ComponentDescription {
    fn from_raw(value: AudioComponentDescription) -> Self {
        Self {
            kind: value.componentType,
            sub_kind: value.componentSubType,
            manufacturer: value.componentManufacturer,
            flags: value.componentFlags,
            flags_mask: value.componentFlagsMask,
        }
    }
}

impl IntoRaw<AudioComponentDescription> for ComponentDescription {
    fn into_raw(self) -> AudioComponentDescription {
        AudioComponentDescription {
            componentType: self.kind,
            componentSubType: self.sub_kind,
            componentManufacturer: self.manufacturer,
            componentFlags: self.flags,
            componentFlagsMask: self.flags_mask,
        }
    }
}

/// A combination of input and output channels an audio unit supports
///
/// `-1` stands for any number of channels
/// `-1` on both sides means any number as long as they match, and `-1` on one
/// side with `-2` on the other means any number on each
/// Lower numbers are a total across every bus, so `-16` is up to 16 channels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChannelSupport {
    /// The number of input channels
    pub inputs: i16,
    /// The number of output channels
    pub outputs: i16,
}

impl FromRaw<AUChannelInfo> for ChannelSupport {
    fn from_raw(value: AUChannelInfo) -> Self {
        Self {
            inputs: value.inChannels,
            outputs: value.outChannels,
        }
    }
}

impl IntoRaw<AUChannelInfo> for ChannelSupport {
    fn into_raw(self) -> AUChannelInfo {
        AUChannelInfo {
            inChannels: self.inputs,
            outChannels: self.outputs,
        }
    }
}

/// A preset of an audio unit
///
/// The presets a unit comes with have numbers from `0`, and a user's own
/// presets have negative ones
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitPreset {
    /// The number of the preset
    pub number: i32,
    /// The name of the preset
    pub name: Option<String>,
}

/// Everything there is to know about a parameter of an audio unit
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UnitParameterInfo {
    /// The name to display
    pub name: String,
    /// The name of the unit, if [`unit`](Self::unit) is
    /// [`ParameterUnit::Custom`]
    pub unit_name: Option<String>,
    /// The group of parameters it belongs to, if any
    /// `0` is for the system's own parameters
    pub clump: Option<u32>,
    /// What the value is measured in
    pub unit: ParameterUnit,
    /// The smallest value it can take
    pub min: f32,
    /// The largest value it can take
    pub max: f32,
    /// The value it has at first
    pub default: f32,
    /// How it behaves and should be displayed
    pub flags: UnitParameterFlags,
}

/// How a parameter of an audio unit behaves, as CoreAudio's raw flags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitParameterFlags(pub u32);

impl UnitParameterFlags {
    fn has(self, flag: AudioUnitParameterOptions) -> bool {
        self.0 & flag.0 != 0
    }

    /// Whether it can be read
    pub fn is_readable(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_IsReadable)
    }

    /// Whether it can be written
    pub fn is_writable(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_IsWritable)
    }

    /// Whether it's a meter, which is only for display
    pub fn is_meter(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_MeterReadOnly)
    }

    /// Whether changes to it can be spread over a render
    pub fn can_ramp(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_CanRamp)
    }

    /// Whether changing it isn't safe while rendering in real time
    pub fn is_non_realtime(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_NonRealTime)
    }

    /// Whether it needs finer steps than usual
    pub fn is_high_resolution(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_IsHighResolution)
    }

    /// Whether it's meant for advanced users
    pub fn is_expert(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_ExpertMode)
    }

    /// Whether changing it can change any other parameter of the unit
    pub fn is_global_meta(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_IsGlobalMeta)
    }

    /// Whether changing it can change other parameters of the same element
    pub fn is_element_meta(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_IsElementMeta)
    }

    /// Whether its values have text of their own, which
    /// [`UNIT_PARAMETER_STRING_FROM_VALUE`](crate::UNIT_PARAMETER_STRING_FROM_VALUE)
    /// gives
    pub fn values_have_strings(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_ValuesHaveStrings)
    }

    /// Whether it's left out of presets
    pub fn is_omitted_from_presets(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_OmitFromPresets)
    }

    /// Whether its history is meant to be plotted
    pub fn plots_history(self) -> bool {
        self.has(AudioUnitParameterOptions::Flag_PlotHistory)
    }
}

/// The name of a parameter, or a group of them, shortened to fit
///
/// Read it with `translate`, which fills in [`name`](Self::name)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct UnitParameterName {
    /// The ID of the parameter or group
    pub id: u32,
    /// The longest name to return, in characters, or `None` for the full name
    pub max_length: Option<u32>,
    /// The name, once it's been read
    pub name: Option<String>,
}

impl UnitParameterName {
    /// Asks for the full name of `id`
    pub fn new(id: u32) -> Self {
        Self {
            id,
            max_length: None,
            name: None,
        }
    }

    /// Asks for a name with at most `max_length` characters
    pub fn with_max_length(id: u32, max_length: u32) -> Self {
        Self {
            max_length: Some(max_length),
            ..Self::new(id)
        }
    }
}

/// The text to display for a value of a parameter
///
/// Read it with `translate`, which fills in [`text`](Self::text)
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UnitParameterString {
    /// The ID of the parameter
    pub id: u32,
    /// The value to describe, or `None` for the value it has at the moment
    pub value: Option<f32>,
    /// The text, once it's been read
    pub text: Option<String>,
}

impl UnitParameterString {
    /// Asks for the text of `value`, or of the current value if it's `None`
    pub fn new(id: u32, value: Option<f32>) -> Self {
        Self {
            id,
            value,
            text: None,
        }
    }
}

/// The value of a parameter that a piece of text stands for
///
/// Read it with `translate`, which fills in [`value`](Self::value)
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UnitParameterValue {
    /// The ID of the parameter
    pub id: u32,
    /// The text to look up
    pub text: String,
    /// The value, once it's been read
    pub value: f32,
}

impl UnitParameterValue {
    /// Asks for the value `text` stands for
    pub fn new(id: u32, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            value: 0.0,
        }
    }
}

/// A parameter that changes along with another
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DependentParameter {
    /// The part of the unit the parameter belongs to
    pub scope: UnitScope,
    /// The ID of the parameter
    pub id: u32,
}

impl FromRaw<AUDependentParameter> for DependentParameter {
    fn from_raw(value: AUDependentParameter) -> Self {
        Self {
            scope: value.mScope.into(),
            id: value.mParameterID,
        }
    }
}

impl IntoRaw<AUDependentParameter> for DependentParameter {
    fn into_raw(self) -> AUDependentParameter {
        AUDependentParameter {
            mScope: self.scope.into(),
            mParameterID: self.id,
        }
    }
}

/// One parameter of an audio unit, and where on the unit it is
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitParameter {
    /// The ID of the parameter
    pub id: u32,
    /// The part of the unit the parameter belongs to
    pub scope: UnitScope,
    /// The element, such as a bus, the parameter belongs to
    pub element: u32,
}

/// How often and for how long to plot a parameter's history
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitParameterHistory {
    /// How many times a second to read the parameter
    pub updates_per_second: f32,
    /// How many seconds to show
    pub duration: f32,
}

impl FromRaw<AudioUnitParameterHistoryInfo> for UnitParameterHistory {
    fn from_raw(value: AudioUnitParameterHistoryInfo) -> Self {
        Self {
            updates_per_second: value.updatesPerSecond,
            duration: value.historyDurationInSeconds,
        }
    }
}

impl IntoRaw<AudioUnitParameterHistoryInfo> for UnitParameterHistory {
    fn into_raw(self) -> AudioUnitParameterHistoryInfo {
        AudioUnitParameterHistoryInfo {
            updatesPerSecond: self.updates_per_second,
            historyDurationInSeconds: self.duration,
        }
    }
}

/// How loud an audio unit makes one frequency
///
/// Read it with `translate`, passing up to 1024 frequencies to measure
/// Any more are left out
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrequencyResponseBin {
    /// The frequency in Hz, which can't be negative
    pub frequency: f64,
    /// The gain at that frequency, once it's been read
    pub magnitude: f64,
}

impl FrequencyResponseBin {
    /// Asks for the gain at `frequency`
    pub fn new(frequency: f64) -> Self {
        Self {
            frequency,
            magnitude: 0.0,
        }
    }
}

impl FromRaw<AudioUnitFrequencyResponseBin> for FrequencyResponseBin {
    fn from_raw(value: AudioUnitFrequencyResponseBin) -> Self {
        Self {
            frequency: value.mFrequency,
            magnitude: value.mMagnitude,
        }
    }
}

impl IntoRaw<AudioUnitFrequencyResponseBin> for FrequencyResponseBin {
    fn into_raw(self) -> AudioUnitFrequencyResponseBin {
        AudioUnitFrequencyResponseBin {
            mFrequency: self.frequency,
            mMagnitude: self.magnitude,
        }
    }
}

/// The bundle and class names of an audio unit's Cocoa views
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct CocoaViewInfo {
    /// The bundle to load the views from
    pub bundle: PathBuf,
    /// The classes that make the views, one for each view the unit has
    pub classes: Vec<String>,
}

/// The name and version of the app hosting an audio unit
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitHostIdentifier {
    /// The name of the app
    pub name: String,
    /// The version, usually with the major, minor and bug fix versions in the
    /// top two, next and lowest bytes
    /// Version 1.2.3 is `0x00010203`
    pub version: u32,
}

/// A mapping from a MIDI message to a parameter of an audio unit
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParameterMIDIMapping {
    /// The part of the unit the parameter belongs to
    pub scope: UnitScope,
    /// The element, such as a bus, the parameter belongs to
    pub element: u32,
    /// The ID of the parameter
    pub id: u32,
    /// How the message is matched and applied
    pub flags: ParameterMIDIMappingFlags,
    /// The smallest value the message sets, if `flags.sub_range` is on
    pub min: f32,
    /// The largest value the message sets, if `flags.sub_range` is on
    pub max: f32,
    /// The status byte of the MIDI message
    pub status: u8,
    /// The first data byte of the MIDI message
    pub data: u8,
}

/// How a [`ParameterMIDIMapping`] is matched and applied
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ParameterMIDIMappingFlags {
    /// Any MIDI channel matches, not only the one in the status byte
    pub any_channel: bool,
    /// Any note matches, not only the one in the data byte
    pub any_note: bool,
    /// The message only covers part of the parameter's range
    pub sub_range: bool,
    /// The message switches the parameter between its two ends, for boolean
    /// parameters
    pub toggle: bool,
    /// The message only covers one half of the MIDI range
    pub bipolar: bool,
    /// That half is the upper one
    pub bipolar_on: bool,
}

impl FromRaw<AUParameterMIDIMapping> for ParameterMIDIMapping {
    fn from_raw(value: AUParameterMIDIMapping) -> Self {
        let has = |flag| value.mFlags.contains(flag);
        Self {
            scope: value.mScope.into(),
            element: value.mElement,
            id: value.mParameterID,
            flags: ParameterMIDIMappingFlags {
                any_channel: has(AUParameterMIDIMappingFlags::AnyChannelFlag),
                any_note: has(AUParameterMIDIMappingFlags::AnyNoteFlag),
                sub_range: has(AUParameterMIDIMappingFlags::SubRange),
                toggle: has(AUParameterMIDIMappingFlags::Toggle),
                bipolar: has(AUParameterMIDIMappingFlags::Bipolar),
                bipolar_on: has(AUParameterMIDIMappingFlags::Bipolar_On),
            },
            min: value.mSubRangeMin,
            max: value.mSubRangeMax,
            status: value.mStatus,
            data: value.mData1,
        }
    }
}

impl IntoRaw<AUParameterMIDIMapping> for ParameterMIDIMapping {
    fn into_raw(self) -> AUParameterMIDIMapping {
        let mut flags = AUParameterMIDIMappingFlags::empty();
        flags.set(
            AUParameterMIDIMappingFlags::AnyChannelFlag,
            self.flags.any_channel,
        );
        flags.set(
            AUParameterMIDIMappingFlags::AnyNoteFlag,
            self.flags.any_note,
        );
        flags.set(AUParameterMIDIMappingFlags::SubRange, self.flags.sub_range);
        flags.set(AUParameterMIDIMappingFlags::Toggle, self.flags.toggle);
        flags.set(AUParameterMIDIMappingFlags::Bipolar, self.flags.bipolar);
        flags.set(
            AUParameterMIDIMappingFlags::Bipolar_On,
            self.flags.bipolar_on,
        );

        AUParameterMIDIMapping {
            mScope: self.scope.into(),
            mElement: self.element,
            mParameterID: self.id,
            mFlags: flags,
            mSubRangeMin: self.min,
            mSubRangeMax: self.max,
            mStatus: self.status,
            mData1: self.data,
            reserved1: 0,
            reserved2: 0,
            reserved3: 0,
        }
    }
}

/// A MIDI controller an audio unit already maps to one of its parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MIDIControlMapping {
    /// The NRPN number of the controller
    pub nrpn: u16,
    /// The number of the controller
    pub control: u8,
    /// The part of the unit the parameter belongs to
    pub scope: UnitScope,
    /// The element, such as a bus, the parameter belongs to
    pub element: u32,
    /// The ID of the parameter
    pub id: u32,
}

impl FromRaw<AudioUnitMIDIControlMapping> for MIDIControlMapping {
    fn from_raw(value: AudioUnitMIDIControlMapping) -> Self {
        Self {
            nrpn: value.midiNRPN,
            control: value.midiControl,
            scope: u32::from(value.scope).into(),
            element: value.element,
            id: value.parameter,
        }
    }
}

impl IntoRaw<AudioUnitMIDIControlMapping> for MIDIControlMapping {
    fn into_raw(self) -> AudioUnitMIDIControlMapping {
        AudioUnitMIDIControlMapping {
            midiNRPN: self.nrpn,
            midiControl: self.control,
            scope: u32::from(self.scope) as u8,
            element: self.element,
            parameter: self.id,
        }
    }
}

/// A plug-in of another format, whose settings an audio unit can take over
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OtherPluginDescription {
    /// The format of the plug-in
    pub format: OtherPluginFormat,
    /// The type of the plug-in, as a four-character code
    pub kind: u32,
    /// Which plug-in of that type it is, as a four-character code
    pub sub_kind: u32,
    /// Who made the plug-in, as a four-character code
    pub manufacturer: u32,
}

impl FromRaw<AudioUnitOtherPluginDesc> for OtherPluginDescription {
    fn from_raw(value: AudioUnitOtherPluginDesc) -> Self {
        Self {
            format: value.format.into(),
            kind: value.plugin.mType,
            sub_kind: value.plugin.mSubType,
            manufacturer: value.plugin.mManufacturer,
        }
    }
}

impl IntoRaw<AudioUnitOtherPluginDesc> for OtherPluginDescription {
    fn into_raw(self) -> AudioUnitOtherPluginDesc {
        AudioUnitOtherPluginDesc {
            format: self.format.into(),
            plugin: AudioClassDescription {
                mType: self.kind,
                mSubType: self.sub_kind,
                mManufacturer: self.manufacturer,
            },
        }
    }
}

/// A parameter value of another plug-in, converted to one of an audio unit
///
/// Read it with `translate`, which fills in [`id`](Self::id) and
/// [`value`](Self::value)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParameterValueTranslation {
    /// The other plug-in
    pub other: OtherPluginDescription,
    /// The ID of the other plug-in's parameter
    pub other_id: u32,
    /// The value of the other plug-in's parameter
    pub other_value: f32,
    /// The ID of the audio unit's parameter, once it's been read
    pub id: u32,
    /// The value for the audio unit's parameter, once it's been read
    pub value: f32,
}

impl ParameterValueTranslation {
    /// Asks what `value` of the parameter `id` of `other` is on the audio unit
    pub fn new(other: OtherPluginDescription, id: u32, value: f32) -> Self {
        Self {
            other,
            other_id: id,
            other_value: value,
            id: 0,
            value: 0.0,
        }
    }
}

impl FromRaw<AudioUnitParameterValueTranslation> for ParameterValueTranslation {
    fn from_raw(value: AudioUnitParameterValueTranslation) -> Self {
        Self {
            other: OtherPluginDescription::from_raw(value.otherDesc),
            other_id: value.otherParamID,
            other_value: value.otherValue,
            id: value.auParamID,
            value: value.auValue,
        }
    }
}

impl IntoRaw<AudioUnitParameterValueTranslation> for ParameterValueTranslation {
    fn into_raw(self) -> AudioUnitParameterValueTranslation {
        AudioUnitParameterValueTranslation {
            otherDesc: self.other.into_raw(),
            otherParamID: self.other_id,
            otherValue: self.other_value,
            auParamID: self.id,
            auValue: self.value,
        }
    }
}

/// The gain of a panner at one distance
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceAttenuation {
    /// The distance, from `0.0` to `1000.0`
    pub distance: f32,
    /// The gain at that distance, from `0.0` to `1.0`
    pub gain: f32,
}

/// When an output unit starts
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitStartTime {
    /// The time to start at
    pub time: Time,
    /// Whether the time is one of the device's input, not its output
    pub is_input: bool,
    /// Whether to start without letting the device adjust the time
    pub dont_consult_device: bool,
    /// Whether to start without letting the HAL adjust the time
    pub dont_consult_hal: bool,
}

impl FromRaw<AudioOutputUnitStartAtTimeParams> for UnitStartTime {
    fn from_raw(value: AudioOutputUnitStartAtTimeParams) -> Self {
        Self {
            time: Time::from_raw(value.mTimestamp),
            is_input: value.mFlags & kAudioDeviceStartTimeIsInputFlag != 0,
            dont_consult_device: value.mFlags & kAudioDeviceStartTimeDontConsultDeviceFlag != 0,
            dont_consult_hal: value.mFlags & kAudioDeviceStartTimeDontConsultHALFlag != 0,
        }
    }
}

impl IntoRaw<AudioOutputUnitStartAtTimeParams> for UnitStartTime {
    fn into_raw(self) -> AudioOutputUnitStartAtTimeParams {
        let flag = |on, flag| if on { flag } else { 0 };
        AudioOutputUnitStartAtTimeParams {
            mTimestamp: self.time.into_raw(),
            mFlags: flag(self.is_input, kAudioDeviceStartTimeIsInputFlag)
                | flag(
                    self.dont_consult_device,
                    kAudioDeviceStartTimeDontConsultDeviceFlag,
                )
                | flag(
                    self.dont_consult_hal,
                    kAudioDeviceStartTimeDontConsultHALFlag,
                ),
        }
    }
}

/// How other audio is turned down during voice chat
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DuckingConfiguration {
    /// Whether to turn it down more while someone talks, and less in between
    pub advanced: bool,
    /// How far to turn it down
    pub level: DuckingLevel,
}

impl FromRaw<AUVoiceIOOtherAudioDuckingConfiguration> for DuckingConfiguration {
    fn from_raw(value: AUVoiceIOOtherAudioDuckingConfiguration) -> Self {
        Self {
            advanced: value.mEnableAdvancedDucking != 0,
            level: value.mDuckingLevel.0.into(),
        }
    }
}

impl IntoRaw<AUVoiceIOOtherAudioDuckingConfiguration> for DuckingConfiguration {
    fn into_raw(self) -> AUVoiceIOOtherAudioDuckingConfiguration {
        AUVoiceIOOtherAudioDuckingConfiguration {
            mEnableAdvancedDucking: self.advanced.into(),
            mDuckingLevel: AUVoiceIOOtherAudioDuckingLevel(self.level.into()),
        }
    }
}

/// The number of input and output channels of a matrix mixer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MatrixDimensions {
    /// The channels of every input bus together
    pub inputs: u32,
    /// The channels of every output bus together
    pub outputs: u32,
}

/// What a meter saw since the last time it was read
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeterClipping {
    /// The highest sample, where anything over `1.0` would clip
    pub peak: f32,
    /// Whether any sample was infinite
    pub saw_infinity: bool,
    /// Whether any sample wasn't a number
    pub saw_nan: bool,
}

impl FromRaw<AudioUnitMeterClipping> for MeterClipping {
    fn from_raw(value: AudioUnitMeterClipping) -> Self {
        Self {
            peak: value.peakValueSinceLastCall,
            saw_infinity: value.sawInfinity != 0,
            saw_nan: value.sawNotANumber != 0,
        }
    }
}

impl IntoRaw<AudioUnitMeterClipping> for MeterClipping {
    fn into_raw(self) -> AudioUnitMeterClipping {
        AudioUnitMeterClipping {
            peakValueSinceLastCall: self.peak,
            sawInfinity: self.saw_infinity.into(),
            sawNotANumber: self.saw_nan.into(),
        }
    }
}

/// Which extra effects the spatial mixer renders for a bus
///
/// The last five are only for the deprecated 3D mixer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SpatialMixerRenderingFlags {
    /// The delay between the sound reaching one ear and the other
    pub inter_aural_delay: bool,
    /// Getting quieter with distance
    pub distance_attenuation: bool,
    /// The change in pitch as the bus moves
    pub doppler_shift: bool,
    /// Getting duller with distance
    pub distance_filter: bool,
    /// Getting more diffuse with distance
    pub distance_diffusion: bool,
    /// Getting quieter with distance in a straight line
    pub linear_distance_attenuation: bool,
    /// The same amount of reverb at any distance
    pub constant_reverb_blend: bool,
}

impl From<u32> for SpatialMixerRenderingFlags {
    fn from(value: u32) -> Self {
        let has = |flag: AU3DMixerRenderingFlags| value & flag.0 != 0;
        Self {
            inter_aural_delay: has(AU3DMixerRenderingFlags::k3DMixerRenderingFlags_InterAuralDelay),
            distance_attenuation: has(
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DistanceAttenuation,
            ),
            doppler_shift: has(AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DopplerShift),
            distance_filter: has(AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DistanceFilter),
            distance_diffusion: has(
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DistanceDiffusion,
            ),
            linear_distance_attenuation: has(
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_LinearDistanceAttenuation,
            ),
            constant_reverb_blend: has(
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_ConstantReverbBlend,
            ),
        }
    }
}

impl From<SpatialMixerRenderingFlags> for u32 {
    fn from(value: SpatialMixerRenderingFlags) -> Self {
        [
            (
                value.inter_aural_delay,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_InterAuralDelay,
            ),
            (
                value.distance_attenuation,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DistanceAttenuation,
            ),
            (
                value.doppler_shift,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DopplerShift,
            ),
            (
                value.distance_filter,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DistanceFilter,
            ),
            (
                value.distance_diffusion,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_DistanceDiffusion,
            ),
            (
                value.linear_distance_attenuation,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_LinearDistanceAttenuation,
            ),
            (
                value.constant_reverb_blend,
                AU3DMixerRenderingFlags::k3DMixerRenderingFlags_ConstantReverbBlend,
            ),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .fold(0, |flags, (_, flag)| flags | flag.0)
    }
}

/// How a bus of the spatial mixer gets quieter with distance
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MixerDistanceParams {
    /// The distance up to which the bus isn't turned down
    pub reference_distance: f32,
    /// The distance past which it isn't turned down any further
    pub max_distance: f32,
    /// The most it's turned down by, in dB
    pub max_attenuation: f32,
}

impl FromRaw<RawMixerDistanceParams> for MixerDistanceParams {
    fn from_raw(value: RawMixerDistanceParams) -> Self {
        Self {
            reference_distance: value.mReferenceDistance,
            max_distance: value.mMaxDistance,
            max_attenuation: value.mMaxAttenuation,
        }
    }
}

impl IntoRaw<RawMixerDistanceParams> for MixerDistanceParams {
    fn into_raw(self) -> RawMixerDistanceParams {
        RawMixerDistanceParams {
            mReferenceDistance: self.reference_distance,
            mMaxDistance: self.max_distance,
            mMaxAttenuation: self.max_attenuation,
        }
    }
}

/// An instrument for the sampler to load from a file
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SamplerInstrument {
    /// The file to load
    pub path: PathBuf,
    /// The kind of file it is
    pub kind: InstrumentKind,
    /// The upper byte of the bank in a sound bank, usually
    /// [`MELODIC_BANK`](Self::MELODIC_BANK) or
    /// [`PERCUSSION_BANK`](Self::PERCUSSION_BANK)
    pub bank_msb: u8,
    /// The lower byte of the bank in a sound bank, usually `0`
    pub bank_lsb: u8,
    /// The number of the preset in the bank, from `0` to `127`
    pub preset: u8,
}

impl SamplerInstrument {
    /// The upper byte of the bank melodic sounds are usually in
    pub const MELODIC_BANK: u8 = 0x79;
    /// The upper byte of the bank percussion is usually in
    pub const PERCUSSION_BANK: u8 = 0x78;

    /// A file that's an instrument by itself, rather than a bank of them
    pub fn new(path: impl Into<PathBuf>, kind: InstrumentKind) -> Self {
        Self {
            path: path.into(),
            kind,
            bank_msb: 0,
            bank_lsb: 0,
            preset: 0,
        }
    }

    /// A melodic preset from a DLS or SoundFont 2 sound bank
    pub fn from_sound_bank(path: impl Into<PathBuf>, preset: u8) -> Self {
        Self {
            bank_msb: Self::MELODIC_BANK,
            preset,
            ..Self::new(path, InstrumentKind::SoundBank)
        }
    }
}

/// A preset for the sampler to load from a sound bank
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SamplerBankPreset {
    /// The sound bank to load
    pub path: PathBuf,
    /// The upper byte of the bank
    pub bank_msb: u8,
    /// The lower byte of the bank
    pub bank_lsb: u8,
    /// The number of the preset in the bank, from `0` to `127`
    pub preset: u8,
}
