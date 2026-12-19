//! Encoders: turn Rust values into the raw bytes CoreAudio takes when writing a property

#![allow(unsafe_code)]

use crate::{
    audio_unit::{RenderContextObserver, UnitFunctionPointer},
    data_types::*,
    errors::{CoreAudioError, ErrorKind},
    property::Qualifier,
    workgroup::OSWorkgroup,
};
use core_foundation::{
    array::{CFArray, CFArrayCreate},
    base::{CFType, TCFType, kCFAllocatorDefault},
    boolean::CFBoolean,
    data::CFData,
    date::CFDate,
    dictionary::CFDictionary,
    number::CFNumber,
    runloop::CFRunLoop,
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
use objc2_core_audio::{
    AudioObjectID, AudioObjectPropertyAddress, AudioServerPlugInCustomPropertyInfo,
    AudioStreamRangedDescription,
};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp, AudioValueRange,
};
use std::{
    ffi::c_void,
    mem::offset_of,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};

/// Serialises a [`PowerHint`] as a native-endian `u32`
pub(crate) fn encode_power_hint(value: PowerHint) -> Qualifier {
    let num: u32 = value.into();
    Qualifier::from_bytes(num.to_ne_bytes().to_vec())
}

/// Serialises a [`ChannelLayout`] as a variable-length `AudioChannelLayout`
pub(crate) fn encode_channel_layout(value: ChannelLayout) -> Qualifier {
    Qualifier::from_bytes(value.to_bytes())
}

/// Encodes a `String` as the `CFStringRef` CoreAudio takes
///
/// The returned value owns the `CFString` the bytes point to, so it has to
/// stay alive until `AudioObjectSetPropertyData` has returned
pub(crate) fn encode_string(value: String) -> Qualifier {
    Qualifier::from_string(&value)
}

/// Encodes an `i32` as native-endian bytes
pub(crate) fn encode_i32(value: i32) -> Qualifier {
    Qualifier::from_bytes(value.to_ne_bytes().to_vec())
}

/// Returns the raw bytes of an `AudioValueRange`
pub(crate) fn value_range_bytes(range: AudioValueRange) -> Vec<u8> {
    let mut bytes = vec![0u8; size_of::<AudioValueRange>()];
    unsafe { std::ptr::write(bytes.as_mut_ptr() as *mut AudioValueRange, range) };
    bytes
}

/// Serialises a [`BufferFrameSizeRange`] as an `AudioValueRange`
pub(crate) fn encode_buffer_size_range(value: BufferFrameSizeRange) -> Qualifier {
    Qualifier::from_bytes(value_range_bytes(value.into()))
}

/// Serialises a [`DBRange`] as an `AudioValueRange`
pub(crate) fn encode_db_range(value: DBRange) -> Qualifier {
    Qualifier::from_bytes(value_range_bytes(value.into()))
}

/// Serialises a [`Scope`] as a native-endian `u32`
pub(crate) fn encode_scope(value: Scope) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value.into()))
}

/// Serialises a [`TerminalType`] as a native-endian `u32`
pub(crate) fn encode_terminal_type(value: TerminalType) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value.into()))
}

/// Serialises a [`TransportType`] as a native-endian `u32`
pub(crate) fn encode_transport_type(value: TransportType) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value.into()))
}

/// Serialises a packed array of [`SampleRateRange`] as `AudioValueRange`s
pub(crate) fn encode_vec_sample_rate_range(value: Vec<SampleRateRange>) -> Qualifier {
    Qualifier::from_bytes(
        value
            .into_iter()
            .flat_map(|range| value_range_bytes(range.into()))
            .collect(),
    )
}

/// Serialises a packed array of [`StreamRangedDescription`] as
/// `AudioStreamRangedDescription`s
pub(crate) fn encode_vec_stream_ranged_description(
    value: Vec<StreamRangedDescription>,
) -> Qualifier {
    Qualifier::from_bytes(
        value
            .into_iter()
            .flat_map(|description| {
                let raw: AudioStreamRangedDescription = description.into();
                let mut bytes = vec![0u8; size_of::<AudioStreamRangedDescription>()];
                unsafe {
                    std::ptr::write(bytes.as_mut_ptr() as *mut AudioStreamRangedDescription, raw)
                };
                bytes
            })
            .collect(),
    )
}

/// Encodes an `f64` as native-endian bytes
pub(crate) fn encode_f64(value: f64) -> Qualifier {
    Qualifier::from_bytes(value.to_ne_bytes().to_vec())
}

/// Native-endian bytes of a `u32`
pub(crate) fn bytes_u32(value: u32) -> Vec<u8> {
    value.to_ne_bytes().to_vec()
}

/// Encodes a `u32` as native-endian bytes
pub(crate) fn encode_u32(value: u32) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value))
}

/// Packed native-endian bytes of a `Vec<u32>`
pub(crate) fn bytes_vec_u32(value: Vec<u32>) -> Vec<u8> {
    value.iter().flat_map(|n| n.to_ne_bytes()).collect()
}

/// Encodes a `Vec<u32>` as a packed array of native-endian bytes
pub(crate) fn encode_vec_u32(value: Vec<u32>) -> Qualifier {
    Qualifier::from_bytes(bytes_vec_u32(value))
}

/// Encodes a `bool` as a `u32` (`0` or `1`) in native-endian bytes
pub(crate) fn encode_bool(value: bool) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value as u32))
}

/// Encodes an `AudioObjectID` (`u32`) as native-endian bytes
pub(crate) fn encode_audio_object_id(value: AudioObjectID) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value))
}

/// Serialises a [`StreamDescription`] into an `AudioStreamBasicDescription`
/// and returns its raw bytes
pub(crate) fn encode_stream_description(value: StreamDescription) -> Qualifier {
    let asbd: AudioStreamBasicDescription = value.into();
    let size = size_of::<AudioStreamBasicDescription>();
    let mut bytes = vec![0u8; size];
    unsafe {
        std::ptr::write(bytes.as_mut_ptr() as *mut AudioStreamBasicDescription, asbd);
    }
    Qualifier::from_bytes(bytes)
}

/// Encodes an `f32` as native-endian bytes
pub(crate) fn encode_f32(value: f32) -> Qualifier {
    Qualifier::from_bytes(value.to_ne_bytes().to_vec())
}

/// Serialises a [`ChannelPair`] as two consecutive native-endian `u32` values
pub(crate) fn encode_channel_pair(value: ChannelPair) -> Qualifier {
    let mut bytes = Vec::with_capacity(8);
    bytes.extend_from_slice(&value.left().to_ne_bytes());
    bytes.extend_from_slice(&value.right().to_ne_bytes());
    Qualifier::from_bytes(bytes)
}

/// Serialises a [`HogMode`] as a native-endian `i32`
pub(crate) fn encode_hog_mode(value: HogMode) -> Qualifier {
    let num: i32 = value.into();
    Qualifier::from_bytes(num.to_ne_bytes().to_vec())
}

/// Serialises a [`ClockAlgorithm`] as a native-endian `u32`
pub(crate) fn encode_clock_algorithm(value: ClockAlgorithm) -> Qualifier {
    Qualifier::from_bytes(bytes_u32(value.into()))
}

/// Encodes a path as the `CFURLRef` CoreAudio takes
///
/// A path that can't be made into a URL encodes as a null reference
pub(crate) fn encode_path(value: PathBuf) -> Qualifier {
    match path_url(&value) {
        Some(url) => Qualifier::from_object(url),
        None => Qualifier::from_bytes(0usize.to_ne_bytes().to_vec()),
    }
}

/// Encodes a `Vec<String>` as the `CFArrayRef` of `CFString`s CoreAudio takes
///
/// The returned value owns the `CFArray` the bytes point to, so it has to
/// stay alive until `AudioObjectSetPropertyData` has returned
pub(crate) fn encode_vec_string(value: Vec<String>) -> Qualifier {
    let strings: Vec<CFString> = value.iter().map(|string| CFString::new(string)).collect();
    Qualifier::from_object(CFArray::from_CFTypes(&strings))
}

/// Serialises a list of channel counts as an `AudioBufferList`, one buffer
/// per count, with no data attached
pub(crate) fn encode_buffer_list_channels(value: Vec<u32>) -> Qualifier {
    let buffers_start = offset_of!(AudioBufferList, mBuffers);
    let size = buffers_start + value.len().max(1) * size_of::<AudioBuffer>();
    let mut bytes = vec![0u8; size];

    bytes[..4].copy_from_slice(&(value.len() as u32).to_ne_bytes());
    for (index, channels) in value.into_iter().enumerate() {
        let start = buffers_start
            + index * size_of::<AudioBuffer>()
            + offset_of!(AudioBuffer, mNumberChannels);
        bytes[start..start + 4].copy_from_slice(&channels.to_ne_bytes());
    }

    Qualifier::from_bytes(bytes)
}

/// Serialises a packed array of [`CustomPropertyInfo`] as
/// `AudioServerPlugInCustomPropertyInfo`s
pub(crate) fn encode_vec_custom_property_info(value: Vec<CustomPropertyInfo>) -> Qualifier {
    Qualifier::from_bytes(
        value
            .into_iter()
            .flat_map(|info| {
                let raw: AudioServerPlugInCustomPropertyInfo = info.into();
                [raw.mSelector, raw.mPropertyDataType, raw.mQualifierDataType]
            })
            .flat_map(u32::to_ne_bytes)
            .collect(),
    )
}

/// Passes `value` through as it is, for data the crate doesn't interpret
pub(crate) fn encode_bytes(value: Vec<u8>) -> Qualifier {
    Qualifier::from_bytes(value)
}

/// Encodes a custom property's value or qualifier the way its declared data
/// type takes it
///
/// CoreFoundation types become a reference to an object the returned value
/// keeps alive, and any other type takes [`CustomValue::Raw`] bytes as they
/// are
/// Returns [`ErrorKind::BadCustomData`] if `value` doesn't fit `data_type`
pub(crate) fn encode_custom(
    data_type: CustomPropertyDataType,
    value: CustomValue,
) -> Result<Qualifier, CoreAudioError> {
    match (data_type, value) {
        (
            CustomPropertyDataType::CFString | CustomPropertyDataType::CFPropertyList,
            CustomValue::String(string) | CustomValue::PropertyList(PropertyList::String(string)),
        ) => Ok(Qualifier::from_string(&string)),
        (CustomPropertyDataType::CFPropertyList, CustomValue::PropertyList(list)) => {
            Ok(Qualifier::from_object(property_list_object(&list)))
        }
        (
            CustomPropertyDataType::None | CustomPropertyDataType::Unknown(_),
            CustomValue::Raw(bytes),
        ) => Ok(Qualifier::from_bytes(bytes)),
        _ => Err(CoreAudioError::from_error_kind(ErrorKind::BadCustomData)),
    }
}

/// Builds the CoreFoundation object for a [`PropertyList`]
pub(crate) fn property_list_object(list: &PropertyList) -> CFType {
    match list {
        PropertyList::String(string) => CFString::new(string).into_CFType(),
        PropertyList::Integer(number) => CFNumber::from(*number).into_CFType(),
        PropertyList::Float(number) => CFNumber::from(*number).into_CFType(),
        PropertyList::Bool(boolean) => CFBoolean::from(*boolean).into_CFType(),
        PropertyList::Data(bytes) => CFData::from_buffer(bytes).into_CFType(),
        PropertyList::Date(time) => CFDate::new(absolute_from_time(*time)).into_CFType(),
        PropertyList::Array(items) => {
            let items: Vec<CFType> = items.iter().map(property_list_object).collect();
            CFArray::from_CFTypes(&items).into_CFType()
        }
        PropertyList::Dictionary(entries) => {
            let pairs: Vec<(CFString, CFType)> = entries
                .iter()
                .map(|(key, value)| (CFString::new(key), property_list_object(value)))
                .collect();
            CFDictionary::from_CFType_pairs(&pairs).into_CFType()
        }
    }
}

// ---- Plain structures ------------

/// Returns the raw bytes of a C structure
pub(crate) fn struct_bytes<T>(value: T) -> Vec<u8> {
    let mut bytes = vec![0u8; size_of::<T>()];
    unsafe { std::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value) };
    bytes
}

/// Converts each value to a C structure, and returns them as a packed array
fn structs_bytes<T: From<U>, U>(values: Vec<U>) -> Vec<u8> {
    let mut bytes = vec![0u8; values.len() * size_of::<T>()];
    for (chunk, value) in bytes.chunks_exact_mut(size_of::<T>()).zip(values) {
        unsafe { std::ptr::write_unaligned(chunk.as_mut_ptr().cast(), T::from(value)) };
    }
    bytes
}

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

/// Serialises a [`Scope`] as the `AudioObjectPropertyScope` it stands for
pub(crate) fn encode_property_scope(value: Scope) -> Qualifier {
    encode_u32(value.property_scope())
}

/// Serialises a [`SliderRange`] as two consecutive native-endian `u32` values
pub(crate) fn encode_slider_range(value: SliderRange) -> Qualifier {
    encode_vec_u32(vec![value.min, value.max])
}

/// Serialises [`MatrixDimensions`] as two consecutive native-endian `u32`
/// values
pub(crate) fn encode_matrix_dimensions(value: MatrixDimensions) -> Qualifier {
    encode_vec_u32(vec![value.inputs, value.outputs])
}

/// Serialises a [`VolumeTransferFunction`] as a native-endian `u32`
pub(crate) fn encode_volume_transfer_function(value: VolumeTransferFunction) -> Qualifier {
    encode_u32(value.into())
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

/// Serialises a [`BufferByteSizeRange`] as an `AudioValueRange`
pub(crate) fn encode_buffer_byte_size_range(value: BufferByteSizeRange) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioValueRange::from(value)))
}

/// Serialises a [`PropertyAddress`] as an `AudioObjectPropertyAddress`
pub(crate) fn encode_property_address(value: PropertyAddress) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioObjectPropertyAddress::from(value)))
}

/// Serialises a [`Time`] as an `AudioTimeStamp`
pub(crate) fn encode_time(value: Time) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioTimeStamp::from(value)))
}

/// Serialises a [`ComponentDescription`] as an `AudioComponentDescription`
pub(crate) fn encode_component_description(value: ComponentDescription) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioComponentDescription::from(value)))
}

/// Serialises a [`UnitParameterHistory`] as an `AudioUnitParameterHistoryInfo`
pub(crate) fn encode_unit_parameter_history(value: UnitParameterHistory) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioUnitParameterHistoryInfo::from(value)))
}

/// Serialises a [`ParameterMIDIMapping`] as an `AUParameterMIDIMapping`
pub(crate) fn encode_parameter_midi_mapping(value: ParameterMIDIMapping) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AUParameterMIDIMapping::from(value)))
}

/// Serialises a [`ParameterValueTranslation`] as an `AudioUnitParameterValueTranslation`
pub(crate) fn encode_parameter_value_translation(value: ParameterValueTranslation) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioUnitParameterValueTranslation::from(
        value,
    )))
}

/// Serialises a [`DuckingConfiguration`] as an `AUVoiceIOOtherAudioDuckingConfiguration`
pub(crate) fn encode_ducking_configuration(value: DuckingConfiguration) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AUVoiceIOOtherAudioDuckingConfiguration::from(
        value,
    )))
}

/// Serialises a [`MeterClipping`] as an `AudioUnitMeterClipping`
pub(crate) fn encode_meter_clipping(value: MeterClipping) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioUnitMeterClipping::from(value)))
}

/// Serialises a [`MixerDistanceParams`] as a `MixerDistanceParams`
pub(crate) fn encode_mixer_distance_params(value: MixerDistanceParams) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(RawMixerDistanceParams::from(value)))
}

/// Serialises a [`UnitStartTime`] as an `AudioOutputUnitStartAtTimeParams`
pub(crate) fn encode_unit_start_time(value: UnitStartTime) -> Qualifier {
    Qualifier::from_bytes(struct_bytes(AudioOutputUnitStartAtTimeParams::from(value)))
}

/// Serialises a packed array of [`StreamDescription`] as
/// `AudioStreamBasicDescription`s
pub(crate) fn encode_vec_stream_description(value: Vec<StreamDescription>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AudioStreamBasicDescription, _>(value))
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

// ---- CoreFoundation objects ------------

/// Makes a file URL, or returns `None` if the path can't be one
pub(crate) fn path_url(path: &Path) -> Option<CFURL> {
    CFURL::from_path(path, path.is_dir())
}

/// Encodes a `String` as a null-terminated string
pub(crate) fn encode_c_string(value: String) -> Qualifier {
    let mut bytes = value.into_bytes();
    bytes.push(0);
    Qualifier::from_bytes(bytes)
}

/// Encodes bytes as the `CFDataRef` CoreAudio takes
pub(crate) fn encode_data(value: Vec<u8>) -> Qualifier {
    Qualifier::from_object(CFData::from_buffer(&value))
}

/// Encodes a [`PropertyList`] as the CoreFoundation object it stands for
pub(crate) fn encode_dictionary(value: PropertyList) -> Qualifier {
    Qualifier::from_object(property_list_object(&value))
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

/// Encodes a run loop as a `CFRunLoopRef`, or a null reference for `None`
pub(crate) fn encode_run_loop(value: Option<CFRunLoop>) -> Qualifier {
    match value {
        Some(run_loop) => Qualifier::from_object(run_loop),
        None => Qualifier::from_bytes(0usize.to_ne_bytes().to_vec()),
    }
}

/// Encodes an [`OSWorkgroup`] as an `os_workgroup_t`
pub(crate) fn encode_os_workgroup(value: OSWorkgroup) -> Qualifier {
    Qualifier::holding(struct_bytes(value.as_ptr() as usize), value)
}

// ---- Translations ------------

/// Room for the C strings CoreAudio returns from a translation
pub(crate) const C_STRING_CAPACITY: usize = 256;

/// An `AudioValueTranslation`, with addresses in place of pointers
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawTranslation {
    pub(crate) input: usize,
    input_size: u32,
    pub(crate) output: usize,
    output_size: u32,
}

/// Serialises an `AudioValueTranslation` from `input` to `output_size` bytes
///
/// `translate` only keeps the bytes, so the memory the structure points to is
/// right behind it, in the same allocation
/// It's spare capacity rather than part of the bytes, because some properties
/// only take data that's exactly as long as the structure
/// Cloning the bytes would leave that memory behind, so the value has to be
/// moved
fn encode_translation(input: &[u8], output_size: usize) -> Qualifier {
    let input_start = size_of::<RawTranslation>();
    // Keeps the output aligned for a pointer
    let output_start = input_start + input.len().next_multiple_of(size_of::<usize>());

    let mut bytes = vec![0u8; output_start + output_size];
    bytes[input_start..input_start + input.len()].copy_from_slice(input);

    let start = bytes.as_mut_ptr();
    let raw = RawTranslation {
        input: start.wrapping_add(input_start) as usize,
        input_size: input.len() as u32,
        output: start.wrapping_add(output_start) as usize,
        output_size: output_size as u32,
    };
    unsafe { std::ptr::write_unaligned(start.cast(), raw) };

    // Leaves the allocation, and what's in it, as it is
    bytes.truncate(input_start);
    Qualifier::from_bytes(bytes)
}

/// Serialises a translation from an ID to a `CFStringRef`
pub(crate) fn encode_id_to_string_translation(value: ValueTranslation<u32, String>) -> Qualifier {
    encode_translation(&value.input().to_ne_bytes(), size_of::<usize>())
}

/// Serialises a translation from an ID to a C string
pub(crate) fn encode_id_to_c_string_translation(value: ValueTranslation<u32, String>) -> Qualifier {
    encode_translation(&value.input().to_ne_bytes(), C_STRING_CAPACITY)
}

/// Serialises a translation from an ID to another
pub(crate) fn encode_id_to_id_translation(value: ValueTranslation<u32, u32>) -> Qualifier {
    encode_translation(&value.input().to_ne_bytes(), size_of::<u32>())
}

/// Serialises a translation from a `CFStringRef` to an object's ID
///
/// The string is retained for the reader to release, so it's only leaked if
/// CoreAudio returns an error
pub(crate) fn encode_string_to_id_translation(
    value: ValueTranslation<String, AudioObjectID>,
) -> Qualifier {
    let string = CFString::new(value.input());
    let pointer = string.as_concrete_TypeRef() as usize;
    std::mem::forget(string);
    encode_translation(&pointer.to_ne_bytes(), size_of::<AudioObjectID>())
}

/// Serialises an [`IOProcStreamUsage`] as an `AudioHardwareIOProcStreamUsage`
pub(crate) fn encode_io_proc_stream_usage(value: IOProcStreamUsage) -> Qualifier {
    let streams = value.streams();
    let mut bytes = value.proc().to_ne_bytes().to_vec();
    bytes.extend((streams.len() as u32).to_ne_bytes());
    for on in streams {
        bytes.extend(u32::from(*on).to_ne_bytes());
    }
    Qualifier::from_bytes(bytes)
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
    use crate::{audio_unit::AudioFile, read::*};

    /// Writes what CoreAudio would to the output of a translation
    fn answer<T>(bytes: &[u8], output: T) {
        let raw: RawTranslation = unsafe { read_struct(bytes) }.unwrap();
        assert!(raw.output_size as usize >= size_of::<T>());
        unsafe { (raw.output as *mut T).write(output) };
    }

    /// The memory a translation points to goes along when its bytes are moved,
    /// as `translate` does
    #[test]
    fn translations() {
        let value = ValueTranslation::new(7);
        let bytes = encode_id_to_id_translation(value).bytes;
        assert_eq!(bytes.len(), 32);
        answer(&bytes, 9u32);
        let read = read_id_to_id_translation(&bytes).unwrap();
        assert_eq!((read.input(), read.output()), (&7, Some(&9)));

        let bytes = encode_id_to_string_translation(ValueTranslation::new(7)).bytes;
        let name = CFString::new("Näme");
        answer(&bytes, name.as_concrete_TypeRef() as usize);
        std::mem::forget(name);
        let read = read_id_to_string_translation(&bytes).unwrap();
        assert_eq!(read.output().unwrap(), "Näme");

        let bytes = encode_id_to_c_string_translation(ValueTranslation::new(7)).bytes;
        answer(&bytes, *b"Name\0");
        let read = read_id_to_c_string_translation(&bytes).unwrap();
        assert_eq!(read.into_output().unwrap(), "Name");

        let value = ValueTranslation::new("uid".to_string());
        let bytes = encode_string_to_id_translation(value).bytes;
        answer(&bytes, 3u32);
        let read = read_string_to_id_translation(&bytes).unwrap();
        assert_eq!((read.input().as_str(), read.output()), ("uid", Some(&3)));
    }

    /// A translation that CoreAudio left alone has no output
    #[test]
    fn unanswered_translations() {
        let bytes = encode_id_to_string_translation(ValueTranslation::new(7)).bytes;
        assert_eq!(
            read_id_to_string_translation(&bytes).unwrap().output(),
            None
        );

        let value = ValueTranslation::new("uid".to_string());
        let bytes = encode_string_to_id_translation(value).bytes;
        assert_eq!(
            read_string_to_id_translation(&bytes).unwrap().output(),
            None
        );

        // `get_property` starts with zeros, which hold no pointers
        assert!(read_id_to_id_translation(&[0; 32]).is_err());
        assert!(read_id_to_id_translation(&[]).is_err());
    }

    /// Structures with a list or flags in them survive being written and read
    #[test]
    fn structures() {
        let usage = IOProcStreamUsage::from_raw(10, vec![true, false, true]);
        let bytes = encode_io_proc_stream_usage(usage.clone()).bytes;
        assert_eq!(bytes.len(), 24);
        assert_eq!(read_io_proc_stream_usage(&bytes).unwrap(), usage);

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

        for scope in [Scope::Global, Scope::Input, Scope::PlayThrough] {
            let bytes = encode_property_scope(scope).bytes;
            assert_eq!(read_property_scope(&bytes).unwrap(), scope);
        }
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
