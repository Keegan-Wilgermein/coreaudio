//! Encoders for the values only Audio Units take

#![allow(unsafe_code)]

use super::{RenderContextObserver, UnitFunctionPointer};
use crate::{data_types::*, encode::*, property::Qualifier, raw::IntoRaw};
use core_foundation::{
    array::{CFArray, CFArrayCreate},
    base::{TCFType, kCFAllocatorDefault},
    data::CFData,
    string::CFString,
    url::{CFURL, CFURLCreateWithString},
};
use objc2_audio_toolbox::{
    AUChannelInfo, AUDependentParameter, AUParameterMIDIMapping,
    AUVoiceIOOtherAudioDuckingConfiguration, AudioComponentDescription,
    AudioOutputUnitStartAtTimeParams, AudioUnitFrequencyResponseBin, AudioUnitMIDIControlMapping,
    AudioUnitMeterClipping, AudioUnitOtherPluginDesc, AudioUnitParameter,
    AudioUnitParameterHistoryInfo, AudioUnitParameterInfo, AudioUnitParameterOptions,
    AudioUnitParameterUnit, AudioUnitParameterValueTranslation,
    MixerDistanceParams as RawMixerDistanceParams, kAudioUnitParameterName_Full,
    kNumberOfResponseFrequencies,
};
use objc2_core_audio_types::AudioTimeStamp;
use std::{
    ffi::c_void,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};

/// Encodes a `u64` as native-endian bytes
pub(crate) fn encode_u64(value: u64) -> Qualifier {
    Qualifier::from_bytes(value.to_ne_bytes().to_vec())
}

/// Encodes a `Vec<i32>` as a packed array of native-endian bytes
pub(crate) fn encode_vec_i32(value: Vec<i32>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<i32, _>(value))
}

/// Encodes a `Vec<f32>` as a packed array of native-endian bytes
pub(crate) fn encode_vec_f32(value: Vec<f32>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<f32, _>(value))
}

/// Encodes a `Vec<f64>` as a packed array of native-endian bytes
pub(crate) fn encode_vec_f64(value: Vec<f64>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<f64, _>(value))
}

/// Serialises a packed array of [`ChannelLayoutTag`] as native-endian `u32`s
pub(crate) fn encode_vec_channel_layout_tag(value: Vec<ChannelLayoutTag>) -> Qualifier {
    encode_vec_u32(value.into_iter().map(|tag| tag.0).collect())
}

/// Serialises [`MatrixDimensions`] as two consecutive native-endian `u32`
/// values
pub(crate) fn encode_matrix_dimensions(value: MatrixDimensions) -> Qualifier {
    encode_vec_u32(vec![value.inputs, value.outputs])
}

/// Serialises a [`MIDIProtocol`] as a native-endian `i32`
pub(crate) fn encode_midi_protocol(value: MIDIProtocol) -> Qualifier {
    encode_i32(value.into())
}

/// Serialises an [`OfflinePreflight`] as a native-endian `u32`
pub(crate) fn encode_offline_preflight(value: OfflinePreflight) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`SampleRateConverterComplexity`] as a native-endian `u32`
pub(crate) fn encode_sample_rate_converter_complexity(
    value: SampleRateConverterComplexity,
) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`SpatializationAlgorithm`] as a native-endian `u32`
pub(crate) fn encode_spatialization_algorithm(value: SpatializationAlgorithm) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`SpatialMixerSourceMode`] as a native-endian `u32`
pub(crate) fn encode_spatial_mixer_source_mode(value: SpatialMixerSourceMode) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`ReverbRoomType`] as a native-endian `u32`
pub(crate) fn encode_reverb_room_type(value: ReverbRoomType) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises an [`AttenuationCurve`] as a native-endian `u32`
pub(crate) fn encode_attenuation_curve(value: AttenuationCurve) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`PersonalizedHRTFMode`] as a native-endian `u32`
pub(crate) fn encode_personalized_hrtf_mode(value: PersonalizedHRTFMode) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`SpatialMixerOutputType`] as a native-endian `u32`
pub(crate) fn encode_spatial_mixer_output_type(value: SpatialMixerOutputType) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`PointSourceInHeadMode`] as a native-endian `u32`
pub(crate) fn encode_point_source_in_head_mode(value: PointSourceInHeadMode) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`NetSendFormat`] as a native-endian `u32`
pub(crate) fn encode_net_send_format(value: NetSendFormat) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`SpeakerConfiguration`] as a native-endian `u32`
pub(crate) fn encode_speaker_configuration(value: SpeakerConfiguration) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises [`SpatialMixerRenderingFlags`] as a native-endian `u32`
pub(crate) fn encode_spatial_mixer_rendering_flags(value: SpatialMixerRenderingFlags) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`RemoteControlEvent`] as a native-endian `u32`
pub(crate) fn encode_remote_control_event(value: RemoteControlEvent) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`Time`] as an `AudioTimeStamp`
pub(crate) fn encode_time(value: Time) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioTimeStamp>(value.into_raw()))
}

/// Serialises a [`ComponentDescription`] as an `AudioComponentDescription`
pub(crate) fn encode_component_description(value: ComponentDescription) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioComponentDescription>(value.into_raw()))
}

/// Serialises a [`UnitParameterHistory`] as an `AudioUnitParameterHistoryInfo`
pub(crate) fn encode_unit_parameter_history(value: UnitParameterHistory) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioUnitParameterHistoryInfo>(
        value.into_raw(),
    ))
}

/// Serialises a [`ParameterMIDIMapping`] as an `AUParameterMIDIMapping`
pub(crate) fn encode_parameter_midi_mapping(value: ParameterMIDIMapping) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AUParameterMIDIMapping>(value.into_raw()))
}

/// Serialises a [`ParameterValueTranslation`] as an `AudioUnitParameterValueTranslation`
pub(crate) fn encode_parameter_value_translation(value: ParameterValueTranslation) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioUnitParameterValueTranslation>(
        value.into_raw(),
    ))
}

/// Serialises a [`DuckingConfiguration`] as an `AUVoiceIOOtherAudioDuckingConfiguration`
pub(crate) fn encode_ducking_configuration(value: DuckingConfiguration) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AUVoiceIOOtherAudioDuckingConfiguration>(
        value.into_raw(),
    ))
}

/// Serialises a [`MeterClipping`] as an `AudioUnitMeterClipping`
pub(crate) fn encode_meter_clipping(value: MeterClipping) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioUnitMeterClipping>(value.into_raw()))
}

/// Serialises a [`MixerDistanceParams`] as a `MixerDistanceParams`
pub(crate) fn encode_mixer_distance_params(value: MixerDistanceParams) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<RawMixerDistanceParams>(value.into_raw()))
}

/// Serialises a [`UnitStartTime`] as an `AudioOutputUnitStartAtTimeParams`
pub(crate) fn encode_unit_start_time(value: UnitStartTime) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioOutputUnitStartAtTimeParams>(
        value.into_raw(),
    ))
}

/// Serialises a packed array of [`ComponentDescription`] as
/// `AudioComponentDescription`s
pub(crate) fn encode_vec_component_description(value: Vec<ComponentDescription>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AudioComponentDescription, _>(value))
}

/// Serialises a packed array of [`ChannelSupport`] as
/// `AUChannelInfo`s
pub(crate) fn encode_vec_channel_support(value: Vec<ChannelSupport>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AUChannelInfo, _>(value))
}

/// Serialises a packed array of [`DependentParameter`] as
/// `AUDependentParameter`s
pub(crate) fn encode_vec_dependent_parameter(value: Vec<DependentParameter>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AUDependentParameter, _>(value))
}

/// Serialises a packed array of [`ParameterMIDIMapping`] as
/// `AUParameterMIDIMapping`s
pub(crate) fn encode_vec_parameter_midi_mapping(value: Vec<ParameterMIDIMapping>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AUParameterMIDIMapping, _>(value))
}

/// Serialises a packed array of [`MIDIControlMapping`] as
/// `AudioUnitMIDIControlMapping`s
pub(crate) fn encode_vec_midi_control_mapping(value: Vec<MIDIControlMapping>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AudioUnitMIDIControlMapping, _>(value))
}

/// Serialises a packed array of [`OtherPluginDescription`] as
/// `AudioUnitOtherPluginDesc`s
pub(crate) fn encode_vec_other_plugin_description(value: Vec<OtherPluginDescription>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AudioUnitOtherPluginDesc, _>(value))
}

/// Serialises a list of [`FrequencyResponseBin`] as an array of
/// `AudioUnitFrequencyResponseBin`s
///
/// Units only answer an array of exactly this length, where a negative
/// frequency marks the first unused bin
pub(crate) fn encode_vec_frequency_response_bin(mut value: Vec<FrequencyResponseBin>) -> Qualifier {
    value.resize(
        kNumberOfResponseFrequencies as usize,
        FrequencyResponseBin::new(-1.0),
    );
    Qualifier::from_bytes(structs_bytes::<AudioUnitFrequencyResponseBin, _>(value))
}

/// Serialises a packed array of [`UnitParameter`] as `AudioUnitParameter`s,
/// which leave out the unit they belong to
pub(crate) fn encode_vec_unit_parameter(value: Vec<UnitParameter>) -> Qualifier {
    Qualifier::from_bytes(
        value
            .into_iter()
            .flat_map(|parameter| {
                struct_bytes(AudioUnitParameter {
                    mAudioUnit: null_mut(),
                    mParameterID: parameter.id,
                    mScope: parameter.scope.into(),
                    mElement: parameter.element,
                })
            })
            .collect(),
    )
}

/// Serialises a list of [`DistanceAttenuation`] as an
/// `AUDistanceAttenuationData`
pub(crate) fn encode_vec_distance_attenuation(value: Vec<DistanceAttenuation>) -> Qualifier {
    let mut bytes = bytes_u32(value.len() as u32);
    for point in value {
        bytes.extend(point.distance.to_ne_bytes());
        bytes.extend(point.gain.to_ne_bytes());
    }
    Qualifier::from_bytes(bytes)
}

/// Encodes bytes as the `CFDataRef` CoreAudio takes, or a null reference for
/// `None`
pub(crate) fn encode_optional_data(value: Option<Vec<u8>>) -> Qualifier {
    match value {
        Some(value) => Qualifier::from_object(CFData::from_buffer(&value)),
        None => Qualifier::from_bytes(0usize.to_ne_bytes().to_vec()),
    }
}

/// Encodes a URL's text as the `CFURLRef` CoreAudio takes
///
/// Text that isn't a URL encodes as a null reference
pub(crate) fn encode_url(value: String) -> Qualifier {
    let url = unsafe {
        CFURLCreateWithString(
            kCFAllocatorDefault,
            CFString::new(&value).as_concrete_TypeRef(),
            null(),
        )
    };
    if url.is_null() {
        return Qualifier::from_bytes(0usize.to_ne_bytes().to_vec());
    }
    Qualifier::from_object(unsafe { CFURL::wrap_under_create_rule(url) })
}

/// Encodes a list of paths as the `CFArrayRef` of `CFURL`s CoreAudio takes
///
/// Paths that can't be made into a URL are left out
pub(crate) fn encode_vec_path(value: Vec<PathBuf>) -> Qualifier {
    let urls: Vec<CFURL> = value.iter().filter_map(|path| path_url(path)).collect();
    Qualifier::from_object(CFArray::from_CFTypes(&urls))
}

// ---- Audio Unit structures with references ------------
//
// These have addresses in place of pointers, since the bindings don't allow
// null where a unit can return it

/// An `AUPreset`
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawPreset {
    pub(crate) number: i32,
    pub(crate) name: usize,
}

/// An `AudioUnitParameterNameInfo`
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawParameterName {
    pub(crate) id: u32,
    pub(crate) max_length: i32,
    pub(crate) name: usize,
}

/// An `AudioUnitParameterStringFromValue`
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawParameterString {
    pub(crate) id: u32,
    pub(crate) value: *const f32,
    pub(crate) text: usize,
}

/// An `AudioUnitParameterValueFromString`
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawParameterValue {
    pub(crate) id: u32,
    pub(crate) text: usize,
    pub(crate) value: f32,
}

/// An `AUSamplerInstrumentData` or `AUSamplerBankPresetData`
#[repr(C)]
struct RawSamplerData {
    url: usize,
    /// The kind, upper and lower bank bytes and preset of an instrument, or the
    /// bank bytes, preset and a reserved byte of a bank's preset
    numbers: [u8; 4],
}

/// Serialises a [`UnitPreset`] as an `AUPreset`
pub(crate) fn encode_unit_preset(value: UnitPreset) -> Qualifier {
    let name = value.name.as_deref().map(CFString::new);
    let raw = RawPreset {
        number: value.number,
        name: name
            .as_ref()
            .map_or(0, |name| name.as_concrete_TypeRef() as usize),
    };
    Qualifier::holding(struct_bytes(raw), name)
}

/// Serialises a list of [`UnitPreset`]s as a `CFArrayRef` of pointers to
/// `AUPreset`s
pub(crate) fn encode_vec_unit_preset(value: Vec<UnitPreset>) -> Qualifier {
    let presets: Vec<Qualifier> = value.into_iter().map(encode_unit_preset).collect();
    let pointers: Vec<*const c_void> = presets
        .iter()
        .map(|preset| preset.bytes.as_ptr().cast())
        .collect();
    let array: CFArray = unsafe {
        CFArray::wrap_under_create_rule(CFArrayCreate(
            kCFAllocatorDefault,
            pointers.as_ptr(),
            pointers.len() as _,
            null(),
        ))
    };
    Qualifier::holding(
        struct_bytes(array.as_concrete_TypeRef() as usize),
        (array, presets),
    )
}

/// Serialises a [`UnitParameterInfo`] as an `AudioUnitParameterInfo`
pub(crate) fn encode_unit_parameter_info(value: UnitParameterInfo) -> Qualifier {
    let name = CFString::new(&value.name);
    let unit_name = value.unit_name.as_deref().map(CFString::new);

    // The names stay this side's to release
    let mut flags = value.flags.0 & !AudioUnitParameterOptions::Flag_CFNameRelease.0;
    flags |= AudioUnitParameterOptions::Flag_HasCFNameString.0;
    if value.clump.is_some() {
        flags |= AudioUnitParameterOptions::Flag_HasClump.0;
    }

    let mut c_name = [0; 52];
    for (place, byte) in c_name[..51].iter_mut().zip(value.name.bytes()) {
        *place = byte as _;
    }

    let raw = AudioUnitParameterInfo {
        name: c_name,
        unitName: unit_name
            .as_ref()
            .map_or(null(), |name| name.as_concrete_TypeRef().cast()),
        clumpID: value.clump.unwrap_or(0),
        cfNameString: name.as_concrete_TypeRef().cast(),
        unit: AudioUnitParameterUnit(value.unit.into()),
        minValue: value.min,
        maxValue: value.max,
        defaultValue: value.default,
        flags: AudioUnitParameterOptions(flags),
    };
    Qualifier::holding(struct_bytes(raw), (name, unit_name))
}

/// Serialises a [`UnitParameterName`] as an `AudioUnitParameterNameInfo`
///
/// The name is left out, because it's what the unit fills in
pub(crate) fn encode_unit_parameter_name(value: UnitParameterName) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(RawParameterName {
        id: value.id,
        max_length: value
            .max_length
            .map_or(kAudioUnitParameterName_Full, |length| {
                length.min(i32::MAX as u32) as i32
            }),
        name: 0,
    }))
}

/// Serialises a [`UnitParameterString`] as an
/// `AudioUnitParameterStringFromValue`
///
/// The text is left out, because it's what the unit fills in
pub(crate) fn encode_unit_parameter_string(value: UnitParameterString) -> Qualifier {
    let number = value.value.map(Box::new);
    let raw = RawParameterString {
        id: value.id,
        value: number.as_deref().map_or(null(), |number| number),
        text: 0,
    };
    Qualifier::holding(struct_bytes(raw), number)
}

/// Serialises a [`UnitParameterValue`] as an
/// `AudioUnitParameterValueFromString`
pub(crate) fn encode_unit_parameter_value(value: UnitParameterValue) -> Qualifier {
    let text = CFString::new(&value.text);
    let raw = RawParameterValue {
        id: value.id,
        text: text.as_concrete_TypeRef() as usize,
        value: value.value,
    };
    Qualifier::holding(struct_bytes(raw), text)
}

/// Serialises a [`CocoaViewInfo`] as an `AudioUnitCocoaViewInfo`
pub(crate) fn encode_cocoa_view_info(value: CocoaViewInfo) -> Qualifier {
    let bundle = path_url(&value.bundle);
    let classes: Vec<CFString> = value
        .classes
        .iter()
        .map(|name| CFString::new(name))
        .collect();

    let bundle_pointer = bundle
        .as_ref()
        .map_or(0, |url| url.as_concrete_TypeRef() as usize);
    let bytes = std::iter::once(bundle_pointer)
        .chain(
            classes
                .iter()
                .map(|name| name.as_concrete_TypeRef() as usize),
        )
        .flat_map(usize::to_ne_bytes)
        .collect();
    Qualifier::holding(bytes, (bundle, classes))
}

/// Serialises a [`UnitHostIdentifier`] as an `AUHostVersionIdentifier`
///
/// The name is kept for as long as the unit, which may not retain it
pub(crate) fn encode_unit_host_identifier(value: UnitHostIdentifier) -> Qualifier {
    #[repr(C)]
    struct RawHostIdentifier {
        name: usize,
        version: u32,
    }

    let name = CFString::new(&value.name);
    let raw = RawHostIdentifier {
        name: name.as_concrete_TypeRef() as usize,
        version: value.version,
    };
    Qualifier::holding_for_life(struct_bytes(raw), name)
}

/// Serialises a [`SamplerInstrument`] as an `AUSamplerInstrumentData`
pub(crate) fn encode_sampler_instrument(value: SamplerInstrument) -> Qualifier {
    encode_sampler_data(
        &value.path,
        [
            value.kind.into(),
            value.bank_msb,
            value.bank_lsb,
            value.preset,
        ],
    )
}

/// Serialises a [`SamplerBankPreset`] as an `AUSamplerBankPresetData`
pub(crate) fn encode_sampler_bank_preset(value: SamplerBankPreset) -> Qualifier {
    encode_sampler_data(
        &value.path,
        [value.bank_msb, value.bank_lsb, value.preset, 0],
    )
}

/// Serialises a file for the sampler along with the numbers that go with it
fn encode_sampler_data(path: &Path, numbers: [u8; 4]) -> Qualifier {
    let url = path_url(path);
    let raw = RawSamplerData {
        url: url
            .as_ref()
            .map_or(0, |url| url.as_concrete_TypeRef() as usize),
        numbers,
    };
    Qualifier::holding(struct_bytes(raw), url)
}

/// Encodes the pointer to a function of an audio unit
pub(crate) fn encode_unit_function_pointer(value: UnitFunctionPointer) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(value.0))
}

/// Encodes the pointer to an audio unit's render context observer
pub(crate) fn encode_render_context_observer(value: RenderContextObserver) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(value.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio_unit::{AudioFile, read::*};
    use core_foundation::base::CFType;

    /// Structures with a list or flags in them survive being written and read
    #[test]
    fn structures() {
        let points = vec![
            DistanceAttenuation {
                distance: 1.0,
                gain: 1.0,
            },
            DistanceAttenuation {
                distance: 10.0,
                gain: 0.5,
            },
        ];
        let bytes = encode_vec_distance_attenuation(points.clone()).bytes;
        assert_eq!(read_vec_distance_attenuation(&bytes).unwrap(), points);

        let mapping = ParameterMIDIMapping {
            scope: UnitScope::Part,
            element: 2,
            id: 3,
            flags: ParameterMIDIMappingFlags {
                any_channel: true,
                sub_range: true,
                bipolar_on: true,
                ..Default::default()
            },
            min: 0.25,
            max: 0.75,
            status: 0xb0,
            data: 7,
        };
        let bytes = encode_vec_parameter_midi_mapping(vec![mapping; 2]).bytes;
        assert_eq!(
            read_vec_parameter_midi_mapping(&bytes).unwrap(),
            [mapping; 2]
        );

        for raw in [0, 0x15, 0x7f] {
            assert_eq!(u32::from(SpatialMixerRenderingFlags::from(raw)), raw);
        }

        let bins = vec![FrequencyResponseBin::new(100.0); 3];
        let bytes = encode_vec_frequency_response_bin(bins.clone()).bytes;
        assert_eq!(bytes.len(), 1024 * 16);
        assert_eq!(read_vec_frequency_response_bin(&bytes).unwrap(), bins);
    }

    /// Structures that refer to CoreFoundation objects survive it too
    #[test]
    fn structures_with_references() {
        let presets = vec![
            UnitPreset {
                number: 0,
                name: Some("Hall".to_string()),
            },
            UnitPreset {
                number: -1,
                name: None,
            },
        ];
        // The reader borrows the name, so it stays the encoder's to release
        let encoded = encode_unit_preset(presets[0].clone());
        assert_eq!(
            read_borrowed_unit_preset(&encoded.bytes).unwrap(),
            presets[0]
        );

        // The reader releases the array, so it needs a reference of its own
        let encoded = encode_vec_unit_preset(presets.clone());
        let array = usize::from_ne_bytes(encoded.bytes[..].try_into().unwrap());
        std::mem::forget(unsafe { CFType::wrap_under_get_rule(array as _) });
        assert_eq!(read_vec_unit_preset(&encoded.bytes).unwrap(), presets);

        let info = UnitParameterInfo {
            name: "Überlong name that doesn't fit in the old fifty-two byte field".to_string(),
            unit_name: Some("wobbles".to_string()),
            clump: Some(3),
            unit: ParameterUnit::Custom,
            min: -1.0,
            max: 1.0,
            default: 0.5,
            flags: UnitParameterFlags(
                AudioUnitParameterOptions::Flag_IsReadable.0
                    | AudioUnitParameterOptions::Flag_HasCFNameString.0
                    | AudioUnitParameterOptions::Flag_HasClump.0,
            ),
        };
        let encoded = encode_unit_parameter_info(info.clone());
        assert_eq!(read_unit_parameter_info(&encoded.bytes).unwrap(), info);

        let value = UnitParameterValue::new(5, "10 Bands");
        let encoded = encode_unit_parameter_value(value.clone());
        assert_eq!(read_unit_parameter_value(&encoded.bytes).unwrap(), value);

        let string = UnitParameterString::new(5, Some(0.5));
        let encoded = encode_unit_parameter_string(string.clone());
        assert_eq!(read_unit_parameter_string(&encoded.bytes).unwrap(), string);
    }

    /// Text that isn't a URL and files that aren't there don't panic
    #[test]
    fn bad_references() {
        assert_eq!(encode_url(String::new()).bytes.len(), 8);
        assert!(AudioFile::open("/there is no such file.wav").is_err());
    }
}
