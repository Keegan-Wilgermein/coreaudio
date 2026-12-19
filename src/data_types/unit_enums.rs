//! Named values for Audio Unit properties that are a single integer

use objc2_audio_toolbox::{
    AUReverbRoomType, AUSpatialMixerAttenuationCurve, AUSpatialMixerOutputType,
    AUSpatialMixerPersonalizedHRTFMode, AUSpatialMixerPointSourceInHeadMode,
    AUSpatialMixerSourceMode, AUSpatializationAlgorithm, AUVoiceIOOtherAudioDuckingLevel,
    AUVoiceIOSpeechActivityEvent, AudioUnitParameterUnit, AudioUnitRemoteControlEvent,
    kAUNetSendPresetFormat_AAC_32kbpspc, kAUNetSendPresetFormat_AAC_40kbpspc,
    kAUNetSendPresetFormat_AAC_48kbpspc, kAUNetSendPresetFormat_AAC_64kbpspc,
    kAUNetSendPresetFormat_AAC_80kbpspc, kAUNetSendPresetFormat_AAC_96kbpspc,
    kAUNetSendPresetFormat_AAC_128kbpspc, kAUNetSendPresetFormat_AAC_LD_32kbpspc,
    kAUNetSendPresetFormat_AAC_LD_40kbpspc, kAUNetSendPresetFormat_AAC_LD_48kbpspc,
    kAUNetSendPresetFormat_AAC_LD_64kbpspc, kAUNetSendPresetFormat_IMA4,
    kAUNetSendPresetFormat_Lossless16, kAUNetSendPresetFormat_Lossless24,
    kAUNetSendPresetFormat_PCMFloat32, kAUNetSendPresetFormat_PCMInt16,
    kAUNetSendPresetFormat_PCMInt24, kAUNetSendPresetFormat_ULaw,
    kAudioUnitSampleRateConverterComplexity_Linear,
    kAudioUnitSampleRateConverterComplexity_Mastering,
    kAudioUnitSampleRateConverterComplexity_Normal, kAudioUnitScope_Global, kAudioUnitScope_Group,
    kAudioUnitScope_Input, kAudioUnitScope_Layer, kAudioUnitScope_LayerItem, kAudioUnitScope_Note,
    kAudioUnitScope_Output, kAudioUnitScope_Part, kInstrumentType_AUPreset,
    kInstrumentType_Audiofile, kInstrumentType_DLSPreset, kInstrumentType_EXS24,
    kOfflinePreflight_NotRequired, kOfflinePreflight_Optional, kOfflinePreflight_Required,
    kOtherPluginFormat_AU, kOtherPluginFormat_Undefined, kOtherPluginFormat_kMAS,
    kOtherPluginFormat_kVST, kSpeakerConfiguration_5_0, kSpeakerConfiguration_HeadPhones,
    kSpeakerConfiguration_Quad, kSpeakerConfiguration_Stereo,
};

raw_enum! {
    /// Which part of an audio unit something belongs to
    ///
    /// Unlike a device's [`Scope`](crate::Scope), it also covers the parts of an
    /// instrument
    UnitScope: u32 {
        /// The unit as a whole
        Global = kAudioUnitScope_Global,
        /// The unit's input buses
        Input = kAudioUnitScope_Input,
        /// The unit's output buses
        Output = kAudioUnitScope_Output,
        /// An instrument's groups, which are MIDI channels
        Group = kAudioUnitScope_Group,
        /// An instrument's parts, each with a sound of its own
        Part = kAudioUnitScope_Part,
        /// A single note
        Note = kAudioUnitScope_Note,
        /// A layer of a part
        Layer = kAudioUnitScope_Layer,
        /// An item in a layer
        LayerItem = kAudioUnitScope_LayerItem,
    }
}

raw_enum! {
    /// What a parameter's value is measured in
    ParameterUnit: u32 {
        /// No unit, generally between `0.0` and `1.0`
        Generic = AudioUnitParameterUnit::Generic.0,
        /// A choice from a list
        Indexed = AudioUnitParameterUnit::Indexed.0,
        /// Off at `0.0`, and on at anything else
        Boolean = AudioUnitParameterUnit::Boolean.0,
        /// A percentage, usually from `0.0` to `100.0`
        Percent = AudioUnitParameterUnit::Percent.0,
        /// Seconds
        Seconds = AudioUnitParameterUnit::Seconds.0,
        /// Sample frames
        SampleFrames = AudioUnitParameterUnit::SampleFrames.0,
        /// A phase in degrees, from `-180.0` to `180.0`
        Phase = AudioUnitParameterUnit::Phase.0,
        /// A multiplier of speed, where `1.0` is unchanged
        Rate = AudioUnitParameterUnit::Rate.0,
        /// Hertz
        Hertz = AudioUnitParameterUnit::Hertz.0,
        /// Cents of pitch relative to the original
        Cents = AudioUnitParameterUnit::Cents.0,
        /// Semitones relative to the original
        RelativeSemitones = AudioUnitParameterUnit::RelativeSemiTones.0,
        /// A MIDI note number, from `0.0` to `127.0`
        MIDINoteNumber = AudioUnitParameterUnit::MIDINoteNumber.0,
        /// A MIDI controller value, from `0.0` to `127.0`
        MIDIController = AudioUnitParameterUnit::MIDIController.0,
        /// Decibels
        Decibels = AudioUnitParameterUnit::Decibels.0,
        /// A gain as a multiplier
        LinearGain = AudioUnitParameterUnit::LinearGain.0,
        /// An angle, from `-180.0` to `180.0`
        Degrees = AudioUnitParameterUnit::Degrees.0,
        /// A crossfade from `0.0` to `100.0` that keeps the power constant
        EqualPowerCrossfade = AudioUnitParameterUnit::EqualPowerCrossfade.0,
        /// A mixer fader, where the cube of the value is the gain
        MixerFaderCurve1 = AudioUnitParameterUnit::MixerFaderCurve1.0,
        /// A stereo position, from `-1.0` (left) to `1.0` (right)
        Pan = AudioUnitParameterUnit::Pan.0,
        /// A distance in metres
        Meters = AudioUnitParameterUnit::Meters.0,
        /// A pitch in cents, where `6900.0` is A at 440 Hz
        AbsoluteCents = AudioUnitParameterUnit::AbsoluteCents.0,
        /// Octaves
        Octaves = AudioUnitParameterUnit::Octaves.0,
        /// Beats per minute
        BPM = AudioUnitParameterUnit::BPM.0,
        /// Beats
        Beats = AudioUnitParameterUnit::Beats.0,
        /// Milliseconds
        Milliseconds = AudioUnitParameterUnit::Milliseconds.0,
        /// A ratio of one value to another
        Ratio = AudioUnitParameterUnit::Ratio.0,
        /// A unit only the audio unit knows
        /// [`UnitParameterInfo::unit_name`](crate::UnitParameterInfo::unit_name)
        /// has its name
        Custom = AudioUnitParameterUnit::CustomUnit.0,
        /// A MIDI 2.0 controller value
        MIDI2Controller = AudioUnitParameterUnit::MIDI2Controller.0,
    }
}

raw_enum! {
    /// The version of the MIDI protocol
    MIDIProtocol: i32 {
        /// MIDI 1.0
        MIDI1 = 1,
        /// MIDI 2.0
        MIDI2 = 2,
    }
}

raw_enum! {
    /// The plug-in format another plug-in has
    OtherPluginFormat: u32 {
        /// No format
        Undefined = kOtherPluginFormat_Undefined,
        /// MOTU Audio System
        MAS = kOtherPluginFormat_kMAS,
        /// Steinberg VST
        VST = kOtherPluginFormat_kVST,
        /// Audio Unit
        AudioUnit = kOtherPluginFormat_AU,
    }
}

raw_enum! {
    /// Whether an offline unit needs to look through its input before processing
    OfflinePreflight: u32 {
        /// It has no use for it
        NotRequired = kOfflinePreflight_NotRequired,
        /// It gives better results with it
        Optional = kOfflinePreflight_Optional,
        /// It can't process without it
        Required = kOfflinePreflight_Required,
    }
}

raw_enum! {
    /// How a converter changes sample rate
    SampleRateConverterComplexity: u32 {
        /// Linear interpolation: the fastest, and the lowest quality
        Linear = kAudioUnitSampleRateConverterComplexity_Linear,
        /// The default
        Normal = kAudioUnitSampleRateConverterComplexity_Normal,
        /// The highest quality, and the most work
        Mastering = kAudioUnitSampleRateConverterComplexity_Mastering,
    }
}

raw_enum! {
    /// A remote control button
    RemoteControlEvent: u32 {
        /// Starts or stops playback
        TogglePlayPause = AudioUnitRemoteControlEvent::TogglePlayPause.0,
        /// Starts or stops recording
        ToggleRecord = AudioUnitRemoteControlEvent::ToggleRecord.0,
        /// Goes back to the start
        Rewind = AudioUnitRemoteControlEvent::Rewind.0,
    }
}

raw_enum! {
    /// Whether someone is talking while their microphone is muted
    SpeechActivity: u32 {
        /// They started talking
        Started = AUVoiceIOSpeechActivityEvent::HasStarted.0,
        /// They stopped talking
        Ended = AUVoiceIOSpeechActivityEvent::HasEnded.0,
    }
}

raw_enum! {
    /// How far other audio is turned down during voice chat
    DuckingLevel: u32 {
        /// What the system does by itself
        Default = AUVoiceIOOtherAudioDuckingLevel::Default.0,
        /// As little as possible, so other audio stays loud
        Min = AUVoiceIOOtherAudioDuckingLevel::Min.0,
        /// In between
        Mid = AUVoiceIOOtherAudioDuckingLevel::Mid.0,
        /// As much as possible, so the voice is clearest
        Max = AUVoiceIOOtherAudioDuckingLevel::Max.0,
    }
}

raw_enum! {
    /// How the spatial mixer places a bus in space
    SpatializationAlgorithm: u32 {
        /// Pans between two speakers
        EqualPowerPanning = AUSpatializationAlgorithm::SpatializationAlgorithm_EqualPowerPanning.0,
        /// A simple model of a head, for headphones
        SphericalHead = AUSpatializationAlgorithm::SpatializationAlgorithm_SphericalHead.0,
        /// A head-related transfer function, for headphones
        HRTF = AUSpatializationAlgorithm::SpatializationAlgorithm_HRTF.0,
        /// Rotates a sound field
        SoundField = AUSpatializationAlgorithm::SpatializationAlgorithm_SoundField.0,
        /// Pans between any arrangement of speakers
        VectorBasedPanning = AUSpatializationAlgorithm::SpatializationAlgorithm_VectorBasedPanning.0,
        /// Leaves stereo as it is
        StereoPassThrough = AUSpatializationAlgorithm::SpatializationAlgorithm_StereoPassThrough.0,
        /// A higher quality head-related transfer function, for headphones
        HRTFHQ = AUSpatializationAlgorithm::SpatializationAlgorithm_HRTFHQ.0,
        /// Whatever suits the mixer's [`SpatialMixerOutputType`]
        UseOutputType = AUSpatializationAlgorithm::SpatializationAlgorithm_UseOutputType.0,
    }
}

raw_enum! {
    /// How the spatial mixer renders the channels of a bus
    SpatialMixerSourceMode: u32 {
        /// Places mono in space, and leaves anything else alone
        SpatializeIfMono = AUSpatialMixerSourceMode::SpatialMixerSourceMode_SpatializeIfMono.0,
        /// Leaves every channel alone
        Bypass = AUSpatialMixerSourceMode::SpatialMixerSourceMode_Bypass.0,
        /// Mixes the bus to mono and places it at one point
        PointSource = AUSpatialMixerSourceMode::SpatialMixerSourceMode_PointSource.0,
        /// Places every channel far away, all around the listener
        AmbienceBed = AUSpatialMixerSourceMode::SpatialMixerSourceMode_AmbienceBed.0,
    }
}

raw_enum! {
    /// The kind of room the spatial mixer's reverb simulates
    ReverbRoomType: u32 {
        /// A small room
        SmallRoom = AUReverbRoomType::ReverbRoomType_SmallRoom.0,
        /// A medium room
        MediumRoom = AUReverbRoomType::ReverbRoomType_MediumRoom.0,
        /// A large room
        LargeRoom = AUReverbRoomType::ReverbRoomType_LargeRoom.0,
        /// A medium hall
        MediumHall = AUReverbRoomType::ReverbRoomType_MediumHall.0,
        /// A large hall
        LargeHall = AUReverbRoomType::ReverbRoomType_LargeHall.0,
        /// A plate reverb
        Plate = AUReverbRoomType::ReverbRoomType_Plate.0,
        /// A medium chamber
        MediumChamber = AUReverbRoomType::ReverbRoomType_MediumChamber.0,
        /// A large chamber
        LargeChamber = AUReverbRoomType::ReverbRoomType_LargeChamber.0,
        /// A cathedral
        Cathedral = AUReverbRoomType::ReverbRoomType_Cathedral.0,
        /// Another large room
        LargeRoom2 = AUReverbRoomType::ReverbRoomType_LargeRoom2.0,
        /// Another medium hall
        MediumHall2 = AUReverbRoomType::ReverbRoomType_MediumHall2.0,
        /// A third medium hall
        MediumHall3 = AUReverbRoomType::ReverbRoomType_MediumHall3.0,
        /// Another large hall
        LargeHall2 = AUReverbRoomType::ReverbRoomType_LargeHall2.0,
    }
}

raw_enum! {
    /// The curve a bus of the spatial mixer gets quieter along with distance
    AttenuationCurve: u32 {
        /// Raises the distance to a power
        Power = AUSpatialMixerAttenuationCurve::SpatialMixerAttenuationCurve_Power.0,
        /// Falls off exponentially
        Exponential = AUSpatialMixerAttenuationCurve::SpatialMixerAttenuationCurve_Exponential.0,
        /// Falls off with the inverse of the distance
        Inverse = AUSpatialMixerAttenuationCurve::SpatialMixerAttenuationCurve_Inverse.0,
        /// Falls off in a straight line
        Linear = AUSpatialMixerAttenuationCurve::SpatialMixerAttenuationCurve_Linear.0,
    }
}

raw_enum! {
    /// Whether the listener's own spatial audio profile is used
    PersonalizedHRTFMode: u32 {
        /// Never
        Off = AUSpatialMixerPersonalizedHRTFMode::SpatialMixerPersonalizedHRTFMode_Off.0,
        /// Always
        On = AUSpatialMixerPersonalizedHRTFMode::SpatialMixerPersonalizedHRTFMode_On.0,
        /// When the output suits it
        Auto = AUSpatialMixerPersonalizedHRTFMode::SpatialMixerPersonalizedHRTFMode_Auto.0,
    }
}

raw_enum! {
    /// The kind of hardware the spatial mixer renders for
    SpatialMixerOutputType: u32 {
        /// Headphones
        Headphones = AUSpatialMixerOutputType::SpatialMixerOutputType_Headphones.0,
        /// The speakers built into the Mac
        BuiltInSpeakers = AUSpatialMixerOutputType::SpatialMixerOutputType_BuiltInSpeakers.0,
        /// Any other speakers
        ExternalSpeakers = AUSpatialMixerOutputType::SpatialMixerOutputType_ExternalSpeakers.0,
    }
}

raw_enum! {
    /// How a point source sounds from inside the listener's head
    PointSourceInHeadMode: u32 {
        /// As mono
        Mono = AUSpatialMixerPointSourceInHeadMode::SpatialMixerPointSourceInHeadMode_Mono.0,
        /// As the channels it has
        Bypass = AUSpatialMixerPointSourceInHeadMode::SpatialMixerPointSourceInHeadMode_Bypass.0,
    }
}

raw_enum! {
    /// The audio format AUNetSend transmits
    ///
    /// Bit rates are for each channel
    NetSendFormat: u32 {
        /// Uncompressed 32-bit float
        PCMFloat32 = kAUNetSendPresetFormat_PCMFloat32,
        /// Uncompressed 24-bit integer
        PCMInt24 = kAUNetSendPresetFormat_PCMInt24,
        /// Uncompressed 16-bit integer
        PCMInt16 = kAUNetSendPresetFormat_PCMInt16,
        /// 24-bit Apple Lossless
        Lossless24 = kAUNetSendPresetFormat_Lossless24,
        /// 16-bit Apple Lossless
        Lossless16 = kAUNetSendPresetFormat_Lossless16,
        /// µ-law
        ULaw = kAUNetSendPresetFormat_ULaw,
        /// IMA 4:1 ADPCM
        IMA4 = kAUNetSendPresetFormat_IMA4,
        /// AAC at 128 kbps
        AAC128 = kAUNetSendPresetFormat_AAC_128kbpspc,
        /// AAC at 96 kbps
        AAC96 = kAUNetSendPresetFormat_AAC_96kbpspc,
        /// AAC at 80 kbps
        AAC80 = kAUNetSendPresetFormat_AAC_80kbpspc,
        /// AAC at 64 kbps
        AAC64 = kAUNetSendPresetFormat_AAC_64kbpspc,
        /// AAC at 48 kbps
        AAC48 = kAUNetSendPresetFormat_AAC_48kbpspc,
        /// AAC at 40 kbps
        AAC40 = kAUNetSendPresetFormat_AAC_40kbpspc,
        /// AAC at 32 kbps
        AAC32 = kAUNetSendPresetFormat_AAC_32kbpspc,
        /// Low delay AAC at 64 kbps
        AACLD64 = kAUNetSendPresetFormat_AAC_LD_64kbpspc,
        /// Low delay AAC at 48 kbps
        AACLD48 = kAUNetSendPresetFormat_AAC_LD_48kbpspc,
        /// Low delay AAC at 40 kbps
        AACLD40 = kAUNetSendPresetFormat_AAC_LD_40kbpspc,
        /// Low delay AAC at 32 kbps
        AACLD32 = kAUNetSendPresetFormat_AAC_LD_32kbpspc,
    }
}

raw_enum! {
    /// The arrangement of speakers the 3D mixer renders for
    SpeakerConfiguration: u32 {
        /// Headphones
        Headphones = kSpeakerConfiguration_HeadPhones,
        /// Two speakers
        Stereo = kSpeakerConfiguration_Stereo,
        /// Four speakers
        Quad = kSpeakerConfiguration_Quad,
        /// Five speakers, with or without a subwoofer
        Surround5 = kSpeakerConfiguration_5_0,
    }
}

raw_enum! {
    /// The kind of file a [`SamplerInstrument`](crate::SamplerInstrument) is in
    InstrumentKind: u8 {
        /// A DLS or SoundFont 2 sound bank
        SoundBank = kInstrumentType_DLSPreset as u8,
        /// An `.aupreset` file
        AUPreset = kInstrumentType_AUPreset as u8,
        /// A single audio file
        AudioFile = kInstrumentType_Audiofile as u8,
        /// A Logic or EXS24 instrument
        EXS24 = kInstrumentType_EXS24 as u8,
    }
}
