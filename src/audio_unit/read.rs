//! Readers for the values only Audio Units return

#![allow(unsafe_code)]

use super::{RenderContextObserver, UnitFunctionPointer, encode::*};
use crate::{data_types::*, errors::CoreAudioError, raw::FromRaw, read::*};
use core_foundation::{
    array::{CFArray, CFArrayRef},
    base::TCFType,
    data::{CFData, CFDataRef},
    string::{CFString, CFStringRef},
    url::{CFURL, CFURLRef},
};
use objc2_audio_toolbox::{
    AUChannelInfo, AUDependentParameter, AUParameterMIDIMapping,
    AUVoiceIOOtherAudioDuckingConfiguration, AudioComponentDescription,
    AudioUnitFrequencyResponseBin, AudioUnitMIDIControlMapping, AudioUnitMeterClipping,
    AudioUnitOtherPluginDesc, AudioUnitParameter, AudioUnitParameterHistoryInfo,
    AudioUnitParameterInfo, AudioUnitParameterOptions, AudioUnitParameterValueTranslation,
    MixerDistanceParams as RawMixerDistanceParams,
};
use objc2_core_audio_types::{AudioStreamBasicDescription, AudioTimeStamp};

/// Reads an `AudioStreamBasicDescription` from `bytes` as it is
pub(crate) fn read_stream_description_raw(
    bytes: &[u8],
) -> Result<AudioStreamBasicDescription, CoreAudioError> {
    unsafe { read_struct(bytes) }
}

/// Reads a `u64` from `bytes` in native byte order
pub(crate) fn read_u64(bytes: &[u8]) -> Result<u64, CoreAudioError> {
    unsafe { read_struct(bytes) }
}

/// Reads a packed array of `i32` values from `bytes`
pub(crate) fn read_vec_i32(bytes: &[u8]) -> Result<Vec<i32>, CoreAudioError> {
    unsafe { read_structs::<i32, _>(bytes) }
}

/// Reads a packed array of `f32` values from `bytes`
pub(crate) fn read_vec_f32(bytes: &[u8]) -> Result<Vec<f32>, CoreAudioError> {
    unsafe { read_structs::<f32, _>(bytes) }
}

/// Reads a packed array of `f64` values from `bytes`
pub(crate) fn read_vec_f64(bytes: &[u8]) -> Result<Vec<f64>, CoreAudioError> {
    unsafe { read_structs::<f64, _>(bytes) }
}

/// Reads a packed array of `AudioChannelLayoutTag` values from `bytes`
pub(crate) fn read_vec_channel_layout_tag(
    bytes: &[u8],
) -> Result<Vec<ChannelLayoutTag>, CoreAudioError> {
    let tags: Vec<u32> = unsafe { read_structs::<u32, _>(bytes) }?;
    Ok(tags.into_iter().map(ChannelLayoutTag).collect())
}

/// Reads two consecutive `u32` values, the inputs and outputs, as
/// [`MatrixDimensions`]
pub(crate) fn read_matrix_dimensions(bytes: &[u8]) -> Result<MatrixDimensions, CoreAudioError> {
    let [inputs, outputs]: [u32; 2] = unsafe { read_struct(bytes) }?;
    Ok(MatrixDimensions { inputs, outputs })
}

/// Reads an `i32` from `bytes` and converts it to a [`MIDIProtocol`]
pub(crate) fn read_midi_protocol(bytes: &[u8]) -> Result<MIDIProtocol, CoreAudioError> {
    read_i32(bytes).map(MIDIProtocol::from)
}

/// Reads a `u32` from `bytes` and converts it to an [`OfflinePreflight`]
pub(crate) fn read_offline_preflight(bytes: &[u8]) -> Result<OfflinePreflight, CoreAudioError> {
    read_u32(bytes).map(OfflinePreflight::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`SampleRateConverterComplexity`]
pub(crate) fn read_sample_rate_converter_complexity(
    bytes: &[u8],
) -> Result<SampleRateConverterComplexity, CoreAudioError> {
    read_u32(bytes).map(SampleRateConverterComplexity::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`SpatializationAlgorithm`]
pub(crate) fn read_spatialization_algorithm(
    bytes: &[u8],
) -> Result<SpatializationAlgorithm, CoreAudioError> {
    read_u32(bytes).map(SpatializationAlgorithm::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`SpatialMixerSourceMode`]
pub(crate) fn read_spatial_mixer_source_mode(
    bytes: &[u8],
) -> Result<SpatialMixerSourceMode, CoreAudioError> {
    read_u32(bytes).map(SpatialMixerSourceMode::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`ReverbRoomType`]
pub(crate) fn read_reverb_room_type(bytes: &[u8]) -> Result<ReverbRoomType, CoreAudioError> {
    read_u32(bytes).map(ReverbRoomType::from)
}

/// Reads a `u32` from `bytes` and converts it to an [`AttenuationCurve`]
pub(crate) fn read_attenuation_curve(bytes: &[u8]) -> Result<AttenuationCurve, CoreAudioError> {
    read_u32(bytes).map(AttenuationCurve::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`PersonalizedHRTFMode`]
pub(crate) fn read_personalized_hrtf_mode(
    bytes: &[u8],
) -> Result<PersonalizedHRTFMode, CoreAudioError> {
    read_u32(bytes).map(PersonalizedHRTFMode::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`SpatialMixerOutputType`]
pub(crate) fn read_spatial_mixer_output_type(
    bytes: &[u8],
) -> Result<SpatialMixerOutputType, CoreAudioError> {
    read_u32(bytes).map(SpatialMixerOutputType::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`PointSourceInHeadMode`]
pub(crate) fn read_point_source_in_head_mode(
    bytes: &[u8],
) -> Result<PointSourceInHeadMode, CoreAudioError> {
    read_u32(bytes).map(PointSourceInHeadMode::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`NetSendFormat`]
pub(crate) fn read_net_send_format(bytes: &[u8]) -> Result<NetSendFormat, CoreAudioError> {
    read_u32(bytes).map(NetSendFormat::from)
}

/// Reads a `u32` from `bytes` and converts it to a [`SpeakerConfiguration`]
pub(crate) fn read_speaker_configuration(
    bytes: &[u8],
) -> Result<SpeakerConfiguration, CoreAudioError> {
    read_u32(bytes).map(SpeakerConfiguration::from)
}

/// Reads a `u32` from `bytes` and converts it to [`SpatialMixerRenderingFlags`]
pub(crate) fn read_spatial_mixer_rendering_flags(
    bytes: &[u8],
) -> Result<SpatialMixerRenderingFlags, CoreAudioError> {
    read_u32(bytes).map(SpatialMixerRenderingFlags::from)
}

/// Reads an `AudioTimeStamp` from `bytes` and converts it to a [`Time`]
pub(crate) fn read_time(bytes: &[u8]) -> Result<Time, CoreAudioError> {
    unsafe { read_struct::<AudioTimeStamp>(bytes) }.map(Time::from_raw)
}

/// Reads an `AudioComponentDescription` from `bytes` and converts it to a [`ComponentDescription`]
pub(crate) fn read_component_description(
    bytes: &[u8],
) -> Result<ComponentDescription, CoreAudioError> {
    unsafe { read_struct::<AudioComponentDescription>(bytes) }.map(ComponentDescription::from_raw)
}

/// Reads an `AudioUnitParameterHistoryInfo` from `bytes` and converts it to a [`UnitParameterHistory`]
pub(crate) fn read_unit_parameter_history(
    bytes: &[u8],
) -> Result<UnitParameterHistory, CoreAudioError> {
    unsafe { read_struct::<AudioUnitParameterHistoryInfo>(bytes) }
        .map(UnitParameterHistory::from_raw)
}

/// Reads an `AUParameterMIDIMapping` from `bytes` and converts it to a [`ParameterMIDIMapping`]
pub(crate) fn read_parameter_midi_mapping(
    bytes: &[u8],
) -> Result<ParameterMIDIMapping, CoreAudioError> {
    unsafe { read_struct::<AUParameterMIDIMapping>(bytes) }.map(ParameterMIDIMapping::from_raw)
}

/// Reads an `AudioUnitParameterValueTranslation` from `bytes` and converts it to a [`ParameterValueTranslation`]
pub(crate) fn read_parameter_value_translation(
    bytes: &[u8],
) -> Result<ParameterValueTranslation, CoreAudioError> {
    unsafe { read_struct::<AudioUnitParameterValueTranslation>(bytes) }
        .map(ParameterValueTranslation::from_raw)
}

/// Reads an `AUVoiceIOOtherAudioDuckingConfiguration` from `bytes` and converts it to a [`DuckingConfiguration`]
pub(crate) fn read_ducking_configuration(
    bytes: &[u8],
) -> Result<DuckingConfiguration, CoreAudioError> {
    unsafe { read_struct::<AUVoiceIOOtherAudioDuckingConfiguration>(bytes) }
        .map(DuckingConfiguration::from_raw)
}

/// Reads an `AudioUnitMeterClipping` from `bytes` and converts it to a [`MeterClipping`]
pub(crate) fn read_meter_clipping(bytes: &[u8]) -> Result<MeterClipping, CoreAudioError> {
    unsafe { read_struct::<AudioUnitMeterClipping>(bytes) }.map(MeterClipping::from_raw)
}

/// Reads a `MixerDistanceParams` from `bytes` and converts it to a [`MixerDistanceParams`]
pub(crate) fn read_mixer_distance_params(
    bytes: &[u8],
) -> Result<MixerDistanceParams, CoreAudioError> {
    unsafe { read_struct::<RawMixerDistanceParams>(bytes) }.map(MixerDistanceParams::from_raw)
}

/// Reads a packed array of `AudioComponentDescription` values and converts each to
/// a [`ComponentDescription`]
pub(crate) fn read_vec_component_description(
    bytes: &[u8],
) -> Result<Vec<ComponentDescription>, CoreAudioError> {
    unsafe { read_structs::<AudioComponentDescription, _>(bytes) }
}

/// Reads a packed array of `AUChannelInfo` values and converts each to
/// a [`ChannelSupport`]
pub(crate) fn read_vec_channel_support(
    bytes: &[u8],
) -> Result<Vec<ChannelSupport>, CoreAudioError> {
    unsafe { read_structs::<AUChannelInfo, _>(bytes) }
}

/// Reads a packed array of `AUDependentParameter` values and converts each to
/// a [`DependentParameter`]
pub(crate) fn read_vec_dependent_parameter(
    bytes: &[u8],
) -> Result<Vec<DependentParameter>, CoreAudioError> {
    unsafe { read_structs::<AUDependentParameter, _>(bytes) }
}

/// Reads a packed array of `AUParameterMIDIMapping` values and converts each to
/// a [`ParameterMIDIMapping`]
pub(crate) fn read_vec_parameter_midi_mapping(
    bytes: &[u8],
) -> Result<Vec<ParameterMIDIMapping>, CoreAudioError> {
    unsafe { read_structs::<AUParameterMIDIMapping, _>(bytes) }
}

/// Reads a packed array of `AudioUnitMIDIControlMapping` values and converts each to
/// a [`MIDIControlMapping`]
pub(crate) fn read_vec_midi_control_mapping(
    bytes: &[u8],
) -> Result<Vec<MIDIControlMapping>, CoreAudioError> {
    unsafe { read_structs::<AudioUnitMIDIControlMapping, _>(bytes) }
}

/// Reads a packed array of `AudioUnitOtherPluginDesc` values and converts each to
/// an [`OtherPluginDescription`]
pub(crate) fn read_vec_other_plugin_description(
    bytes: &[u8],
) -> Result<Vec<OtherPluginDescription>, CoreAudioError> {
    unsafe { read_structs::<AudioUnitOtherPluginDesc, _>(bytes) }
}

/// Reads an array of `AudioUnitFrequencyResponseBin`s, up to the one with a
/// negative frequency that marks the end
pub(crate) fn read_vec_frequency_response_bin(
    bytes: &[u8],
) -> Result<Vec<FrequencyResponseBin>, CoreAudioError> {
    let mut bins: Vec<FrequencyResponseBin> =
        unsafe { read_structs::<AudioUnitFrequencyResponseBin, _>(bytes) }?;
    let end = bins.iter().position(|bin| bin.frequency < 0.0);
    bins.truncate(end.unwrap_or(bins.len()));
    Ok(bins)
}

/// Reads a packed array of `AudioUnitParameter` values and converts each to
/// a [`UnitParameter`]
pub(crate) fn read_vec_unit_parameter(bytes: &[u8]) -> Result<Vec<UnitParameter>, CoreAudioError> {
    if !bytes.len().is_multiple_of(size_of::<AudioUnitParameter>()) {
        return Err(bad_data());
    }
    bytes
        .chunks_exact(size_of::<AudioUnitParameter>())
        .map(|chunk| {
            let raw: AudioUnitParameter = unsafe { read_struct(chunk) }?;
            Ok(UnitParameter {
                id: raw.mParameterID,
                scope: raw.mScope.into(),
                element: raw.mElement,
            })
        })
        .collect()
}

/// Reads an `AUDistanceAttenuationData`: a count, then that many pairs of a
/// distance and a gain
pub(crate) fn read_vec_distance_attenuation(
    bytes: &[u8],
) -> Result<Vec<DistanceAttenuation>, CoreAudioError> {
    let count = read_u32(bytes)? as usize;
    bytes[size_of::<u32>()..]
        .chunks_exact(size_of::<[f32; 2]>())
        .take(count)
        .map(|chunk| {
            let [distance, gain]: [f32; 2] = unsafe { read_struct(chunk) }?;
            Ok(DistanceAttenuation { distance, gain })
        })
        .collect()
}

/// Copies a string without releasing it, or returns `None` if it's null
unsafe fn copy_string(pointer: usize) -> Option<String> {
    (pointer != 0)
        .then(|| unsafe { CFString::wrap_under_get_rule(pointer as CFStringRef) }.to_string())
}

/// Reads a `CFDataRef` from `bytes` and copies what it holds
///
/// CoreAudio hands the caller ownership of the data, so it is released here
pub(crate) fn read_data(bytes: &[u8]) -> Result<Vec<u8>, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    Ok(unsafe { CFData::wrap_under_create_rule(pointer as CFDataRef) }.to_vec())
}

/// Reads a `CFURLRef` from `bytes` and returns it as text
///
/// CoreAudio hands the caller ownership of the URL, so it is released here
pub(crate) fn read_url(bytes: &[u8]) -> Result<String, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    let url = unsafe { CFURL::wrap_under_create_rule(pointer as CFURLRef) };
    Ok(url.get_string().to_string())
}

/// Reads an `AUPreset` from `bytes`
///
/// The unit hands the caller ownership of the name, so it is released here
pub(crate) fn read_unit_preset(bytes: &[u8]) -> Result<UnitPreset, CoreAudioError> {
    let raw: RawPreset = unsafe { read_struct(bytes) }?;
    Ok(UnitPreset {
        number: raw.number,
        name: unsafe { take_string(raw.name) },
    })
}

/// Reads an `AUPreset` whose name still belongs to the unit
pub(crate) fn read_borrowed_unit_preset(bytes: &[u8]) -> Result<UnitPreset, CoreAudioError> {
    let raw: RawPreset = unsafe { read_struct(bytes) }?;
    Ok(UnitPreset {
        number: raw.number,
        name: unsafe { copy_string(raw.name) },
    })
}

/// Reads a `CFArrayRef` of pointers to `AUPreset`s
///
/// The unit hands the caller ownership of the array, so it is released here
/// The presets and their names belong to the unit
pub(crate) fn read_vec_unit_preset(bytes: &[u8]) -> Result<Vec<UnitPreset>, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    let array: CFArray = unsafe { CFArray::wrap_under_create_rule(pointer as CFArrayRef) };
    Ok(array
        .iter()
        .filter(|preset| !preset.is_null())
        .map(|preset| {
            let raw = unsafe { preset.cast::<RawPreset>().read_unaligned() };
            UnitPreset {
                number: raw.number,
                name: unsafe { copy_string(raw.name) },
            }
        })
        .collect())
}

/// Reads an `AudioUnitParameterInfo` from `bytes`
///
/// Its flags say whether it has a `CFStringRef` for a name, and whether the
/// names are the caller's to release
pub(crate) fn read_unit_parameter_info(bytes: &[u8]) -> Result<UnitParameterInfo, CoreAudioError> {
    let raw: AudioUnitParameterInfo = unsafe { read_struct(bytes) }?;
    let has = |flag: AudioUnitParameterOptions| raw.flags.0 & flag.0 != 0;
    let unit = ParameterUnit::from(raw.unit.0);

    let string = |pointer: usize| unsafe {
        if has(AudioUnitParameterOptions::Flag_CFNameRelease) {
            take_string(pointer)
        } else {
            copy_string(pointer)
        }
    };

    let name = has(AudioUnitParameterOptions::Flag_HasCFNameString)
        .then(|| string(raw.cfNameString as usize))
        .flatten();
    let unit_name = (unit == ParameterUnit::Custom)
        .then(|| string(raw.unitName as usize))
        .flatten();

    Ok(UnitParameterInfo {
        name: match name {
            Some(name) => name,
            None => read_c_string(&raw.name.map(|byte| byte as u8))?,
        },
        unit_name,
        clump: has(AudioUnitParameterOptions::Flag_HasClump).then_some(raw.clumpID),
        unit,
        min: raw.minValue,
        max: raw.maxValue,
        default: raw.defaultValue,
        flags: UnitParameterFlags(raw.flags.0),
    })
}

/// Reads an `AudioUnitParameterNameInfo` from `bytes`
///
/// The unit hands the caller ownership of the name, so it is released here
pub(crate) fn read_unit_parameter_name(bytes: &[u8]) -> Result<UnitParameterName, CoreAudioError> {
    let raw: RawParameterName = unsafe { read_struct(bytes) }?;
    Ok(UnitParameterName {
        id: raw.id,
        max_length: u32::try_from(raw.max_length).ok(),
        name: unsafe { take_string(raw.name) },
    })
}

/// Reads an `AudioUnitParameterStringFromValue` from `bytes`
///
/// The unit hands the caller ownership of the text, so it is released here
pub(crate) fn read_unit_parameter_string(
    bytes: &[u8],
) -> Result<UnitParameterString, CoreAudioError> {
    let raw: RawParameterString = unsafe { read_struct(bytes) }?;
    Ok(UnitParameterString {
        id: raw.id,
        // Points to the value the encoder made, or nothing
        value: unsafe { raw.value.as_ref() }.copied(),
        text: unsafe { take_string(raw.text) },
    })
}

/// Reads an `AudioUnitParameterValueFromString` from `bytes`
///
/// The text is the one the encoder made, so it isn't released here
pub(crate) fn read_unit_parameter_value(
    bytes: &[u8],
) -> Result<UnitParameterValue, CoreAudioError> {
    let raw: RawParameterValue = unsafe { read_struct(bytes) }?;
    Ok(UnitParameterValue {
        id: raw.id,
        text: unsafe { copy_string(raw.text) }.ok_or_else(bad_data)?,
        value: raw.value,
    })
}

/// Reads an `AudioUnitCocoaViewInfo`: a `CFURLRef` to a bundle, then a
/// `CFStringRef` for each class
///
/// The unit hands the caller ownership of them all, so they are released here
pub(crate) fn read_cocoa_view_info(bytes: &[u8]) -> Result<CocoaViewInfo, CoreAudioError> {
    let mut pointers = bytes
        .chunks_exact(size_of::<usize>())
        .map(|chunk| unsafe { read_struct::<usize>(chunk) });

    let bundle = pointers.next().ok_or_else(bad_data)??;
    let classes = pointers
        .filter_map(|pointer| {
            pointer
                .map(|pointer| unsafe { take_string(pointer) })
                .transpose()
        })
        .collect::<Result<_, _>>()?;

    Ok(CocoaViewInfo {
        bundle: read_path(&bundle.to_ne_bytes())?,
        classes,
    })
}

/// Reads the pointer to a function of an audio unit
pub(crate) fn read_unit_function_pointer(
    bytes: &[u8],
) -> Result<UnitFunctionPointer, CoreAudioError> {
    unsafe { read_struct(bytes) }.map(UnitFunctionPointer)
}

/// Reads the pointer to an audio unit's render context observer
pub(crate) fn read_render_context_observer(
    bytes: &[u8],
) -> Result<RenderContextObserver, CoreAudioError> {
    unsafe { read_struct(bytes) }.map(RenderContextObserver)
}
