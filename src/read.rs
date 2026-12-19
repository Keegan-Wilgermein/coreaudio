//! Readers: turn the raw bytes CoreAudio returns for a property into Rust values

#![allow(unsafe_code)]

use crate::{
    audio_unit::{RenderContextObserver, UnitFunctionPointer},
    data_types::*,
    encode::{
        C_STRING_CAPACITY, RawParameterName, RawParameterString, RawParameterValue, RawPreset,
        RawTranslation,
    },
    errors::{CoreAudioError, ErrorKind},
    workgroup::OSWorkgroup,
};
use core_foundation::{
    array::{CFArray, CFArrayRef},
    base::{CFType, CFTypeRef, TCFType},
    boolean::CFBoolean,
    data::{CFData, CFDataRef},
    date::CFDate,
    dictionary::CFDictionary,
    number::{CFNumber, CFNumberIsFloatType},
    runloop::{CFRunLoop, CFRunLoopRef},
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
use objc2_core_audio::{
    AudioObjectID, AudioObjectPropertyAddress, AudioServerPlugInCustomPropertyInfo,
    AudioStreamRangedDescription,
};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp, AudioValueRange,
};
use std::{ffi::c_void, mem::offset_of, path::PathBuf, ptr::NonNull};

/// Reads a variable-length `AudioChannelLayout` from `bytes`
pub(crate) fn read_channel_layout(bytes: &[u8]) -> Result<ChannelLayout, CoreAudioError> {
    ChannelLayout::from_bytes(bytes)
}

/// Reads a `CFStringRef` from `bytes` and converts it to a Rust `String`
///
/// CoreAudio hands the caller ownership of the string, so it is released here
pub(crate) fn read_string(bytes: &[u8]) -> Result<String, CoreAudioError> {
    if bytes.len() != size_of::<CFStringRef>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::CFStringConversion,
        ));
    }

    let ptr = usize::from_ne_bytes(
        bytes[..size_of::<usize>()]
            .try_into()
            .map_err(|_| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))?,
    ) as CFStringRef;

    if ptr.is_null() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::CFStringConversion,
        ));
    }

    let cf_string = unsafe { CFString::wrap_under_create_rule(ptr) };
    Ok(cf_string.to_string())
}

/// Reads a `u32` from `bytes` and returns `true` if it is non-zero
pub(crate) fn read_bool(bytes: &[u8]) -> Result<bool, CoreAudioError> {
    let value = u32::from_ne_bytes(match bytes[..4].try_into() {
        Ok(value) => value,
        Err(_) => return Err(CoreAudioError::from_error_kind(ErrorKind::BoolConversion)),
    }) != 0;

    Ok(value)
}

/// Reads an `f64` from `bytes` in native byte order
pub(crate) fn read_f64(bytes: &[u8]) -> Result<f64, CoreAudioError> {
    let value = f64::from_ne_bytes(match bytes[..8].try_into() {
        Ok(value) => value,
        Err(_) => return Err(CoreAudioError::from_error_kind(ErrorKind::FPConversion)),
    });

    Ok(value)
}

/// Reads a `u32` from `bytes` in native byte order
pub(crate) fn read_u32(bytes: &[u8]) -> Result<u32, CoreAudioError> {
    let value = u32::from_ne_bytes(match bytes[..4].try_into() {
        Ok(value) => value,
        Err(_) => return Err(CoreAudioError::from_error_kind(ErrorKind::U32Conversion)),
    });

    Ok(value)
}

/// Reads an `i32` from `bytes` in native byte order
pub(crate) fn read_i32(bytes: &[u8]) -> Result<i32, CoreAudioError> {
    let value = i32::from_ne_bytes(match bytes[..4].try_into() {
        Ok(value) => value,
        Err(_) => return Err(CoreAudioError::from_error_kind(ErrorKind::I32Conversion)),
    });

    Ok(value)
}

/// Reads a single `AudioObjectID` (`u32`) from `bytes`
pub(crate) fn read_audio_object_id(bytes: &[u8]) -> Result<AudioObjectID, CoreAudioError> {
    let value = u32::from_ne_bytes(match bytes[..4].try_into() {
        Ok(value) => value,
        Err(_) => {
            return Err(CoreAudioError::from_error_kind(
                ErrorKind::AudioObjectIdConversion,
            ));
        }
    });

    Ok(value)
}

/// Reads an `AudioStreamBasicDescription` from `bytes` and converts it to
/// a [`StreamDescription`]
pub(crate) fn read_stream_description(bytes: &[u8]) -> Result<StreamDescription, CoreAudioError> {
    if bytes.len() != size_of::<AudioStreamBasicDescription>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::StreamDescriptionConversion,
        ));
    }

    let asbd = unsafe { std::ptr::read(bytes.as_ptr() as *const AudioStreamBasicDescription) };

    Ok(StreamDescription::from(asbd))
}

/// Reads an `AudioValueRange` from `bytes` and converts it to a
/// [`BufferFrameSizeRange`]
pub(crate) fn read_buffer_size_range(bytes: &[u8]) -> Result<BufferFrameSizeRange, CoreAudioError> {
    if bytes.len() != size_of::<AudioValueRange>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::ValueRangeConversion,
        ));
    }

    let range = unsafe { std::ptr::read(bytes.as_ptr() as *const AudioValueRange) };

    Ok(BufferFrameSizeRange::from(range))
}

/// Reads a packed array of `AudioObjectID` values from `bytes`
pub(crate) fn read_vec_audio_object_id(bytes: &[u8]) -> Result<Vec<AudioObjectID>, CoreAudioError> {
    if !bytes.len().is_multiple_of(size_of::<AudioObjectID>()) {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::AudioObjectIdConversion,
        ));
    }

    Ok(bytes
        .chunks(size_of::<AudioObjectID>())
        .map(|chunk| AudioObjectID::from_ne_bytes(chunk.try_into().unwrap()))
        .collect())
}

/// Reads a packed array of `AudioValueRange` values and converts each to a
/// [`SampleRateRange`]
pub(crate) fn read_vec_sample_rate_range(
    bytes: &[u8],
) -> Result<Vec<SampleRateRange>, CoreAudioError> {
    if !bytes.len().is_multiple_of(size_of::<AudioValueRange>()) {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::ValueRangeConversion,
        ));
    }

    Ok(bytes
        .chunks(size_of::<AudioValueRange>())
        .map(|chunk| unsafe {
            SampleRateRange::from(std::ptr::read(chunk.as_ptr() as *const AudioValueRange))
        })
        .collect())
}

/// Reads a packed array of `AudioStreamRangedDescription` values and converts
/// each to a [`StreamRangedDescription`]
pub(crate) fn read_vec_stream_ranged_description(
    bytes: &[u8],
) -> Result<Vec<StreamRangedDescription>, CoreAudioError> {
    if !bytes
        .len()
        .is_multiple_of(size_of::<AudioStreamRangedDescription>())
    {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::StreamDescriptionConversion,
        ));
    }

    Ok(bytes
        .chunks(size_of::<AudioStreamRangedDescription>())
        .map(|chunk| unsafe {
            StreamRangedDescription::from(std::ptr::read(
                chunk.as_ptr() as *const AudioStreamRangedDescription
            ))
        })
        .collect())
}

/// Reads an `f32` from `bytes` in native byte order
pub(crate) fn read_f32(bytes: &[u8]) -> Result<f32, CoreAudioError> {
    let value = f32::from_ne_bytes(match bytes[..4].try_into() {
        Ok(value) => value,
        Err(_) => return Err(CoreAudioError::from_error_kind(ErrorKind::FPConversion)),
    });

    Ok(value)
}

/// Reads two consecutive `u32` values from `bytes` and returns them as a
/// [`ChannelPair`]
pub(crate) fn read_channel_pair(bytes: &[u8]) -> Result<ChannelPair, CoreAudioError> {
    if bytes.len() < 8 {
        return Err(CoreAudioError::from_error_kind(ErrorKind::U32Conversion));
    }

    let a = u32::from_ne_bytes(
        bytes[..4]
            .try_into()
            .map_err(|_| CoreAudioError::from_error_kind(ErrorKind::U32Conversion))?,
    );
    let b = u32::from_ne_bytes(
        bytes[4..8]
            .try_into()
            .map_err(|_| CoreAudioError::from_error_kind(ErrorKind::U32Conversion))?,
    );

    Ok([a, b].into())
}

/// Reads an `AudioValueRange` from `bytes` and converts it to a [`DBRange`]
pub(crate) fn read_db_range(bytes: &[u8]) -> Result<DBRange, CoreAudioError> {
    if bytes.len() != size_of::<AudioValueRange>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::ValueRangeConversion,
        ));
    }

    Ok(unsafe { std::ptr::read(bytes.as_ptr() as *const AudioValueRange) }.into())
}

/// Reads an `i32` from `bytes` and converts it to a [`HogMode`]
pub(crate) fn read_hog_mode(bytes: &[u8]) -> Result<HogMode, CoreAudioError> {
    if bytes.len() != size_of::<i32>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::HogModeConversion,
        ));
    }

    Ok(unsafe { std::ptr::read(bytes.as_ptr() as *const i32) }.into())
}

/// Reads a `u32` from `bytes` and converts it to a [`Scope`]
pub(crate) fn read_scope(bytes: &[u8]) -> Result<Scope, CoreAudioError> {
    if bytes.len() != size_of::<u32>() {
        return Err(CoreAudioError::from_error_kind(ErrorKind::ScopeConversion));
    }

    unsafe { std::ptr::read(bytes.as_ptr() as *const u32) }.try_into()
}

/// Reads a `u32` from `bytes` and converts it to a [`PowerHint`]
pub(crate) fn read_power_hint(bytes: &[u8]) -> Result<PowerHint, CoreAudioError> {
    if bytes.len() != size_of::<u32>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::PowerHintConversion,
        ));
    }

    unsafe { std::ptr::read(bytes.as_ptr() as *const u32) }.try_into()
}

/// Reads a `u32` from `bytes` and converts it to a [`TerminalType`]
pub(crate) fn read_terminal_type(bytes: &[u8]) -> Result<TerminalType, CoreAudioError> {
    if bytes.len() != size_of::<u32>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::PowerHintConversion,
        ));
    }

    Ok(unsafe { std::ptr::read(bytes.as_ptr() as *const u32) }.into())
}

/// Reads a `u32` from `bytes` and converts it to a [`TransportType`]
pub(crate) fn read_transport_type(bytes: &[u8]) -> Result<TransportType, CoreAudioError> {
    if bytes.len() != size_of::<u32>() {
        return Err(CoreAudioError::from_error_kind(
            ErrorKind::PowerHintConversion,
        ));
    }

    Ok(unsafe { std::ptr::read(bytes.as_ptr() as *const u32) }.into())
}

/// Reads a `u32` from `bytes` and converts it to a [`ClockAlgorithm`]
pub(crate) fn read_clock_algorithm(bytes: &[u8]) -> Result<ClockAlgorithm, CoreAudioError> {
    read_u32(bytes).map(ClockAlgorithm::from)
}

/// Reads a pointer-sized CoreFoundation reference from `bytes`, or `None`
/// if it isn't one or is null
fn read_cf_pointer(bytes: &[u8]) -> Option<usize> {
    let pointer = usize::from_ne_bytes(bytes.try_into().ok()?);
    (pointer != 0).then_some(pointer)
}

/// Reads a `CFURLRef` from `bytes` and converts it to a file system path
///
/// CoreAudio hands the caller ownership of the URL, so it is released here
pub(crate) fn read_path(bytes: &[u8]) -> Result<PathBuf, CoreAudioError> {
    let pointer = read_cf_pointer(bytes)
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))?;

    let url = unsafe { CFURL::wrap_under_create_rule(pointer as CFURLRef) };
    url.to_path()
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))
}

/// Reads a `CFArrayRef` of `CFString`s from `bytes` and converts it to a
/// `Vec<String>`
///
/// CoreAudio hands the caller ownership of the array, so it is released here
pub(crate) fn read_vec_string(bytes: &[u8]) -> Result<Vec<String>, CoreAudioError> {
    let pointer = read_cf_pointer(bytes)
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))?;

    let array: CFArray<CFString> =
        unsafe { CFArray::wrap_under_create_rule(pointer as CFArrayRef) };
    Ok(array.iter().map(|string| string.to_string()).collect())
}

/// Reads an `AudioBufferList` from `bytes` and returns the channel count of
/// each buffer (stream) in it
pub(crate) fn read_buffer_list_channels(bytes: &[u8]) -> Result<Vec<u32>, CoreAudioError> {
    let buffers_start = offset_of!(AudioBufferList, mBuffers);
    let channels_offset = offset_of!(AudioBuffer, mNumberChannels);

    let count = read_u32(bytes)? as usize;
    let end = buffers_start + count * size_of::<AudioBuffer>();
    if bytes.len() < end {
        return Err(CoreAudioError::from_error_kind(ErrorKind::U32Conversion));
    }

    bytes[buffers_start..end]
        .chunks(size_of::<AudioBuffer>())
        .map(|buffer| read_u32(&buffer[channels_offset..]))
        .collect()
}

/// Reads a packed array of `AudioServerPlugInCustomPropertyInfo` values and
/// converts each to a [`CustomPropertyInfo`]
pub(crate) fn read_vec_custom_property_info(
    bytes: &[u8],
) -> Result<Vec<CustomPropertyInfo>, CoreAudioError> {
    if !bytes
        .len()
        .is_multiple_of(size_of::<AudioServerPlugInCustomPropertyInfo>())
    {
        return Err(CoreAudioError::from_error_kind(ErrorKind::U32Conversion));
    }

    Ok(bytes
        .chunks(size_of::<AudioServerPlugInCustomPropertyInfo>())
        .map(|chunk| unsafe {
            CustomPropertyInfo::from(std::ptr::read_unaligned(
                chunk.as_ptr() as *const AudioServerPlugInCustomPropertyInfo
            ))
        })
        .collect())
}

/// Returns `bytes` as they are, for data the crate doesn't interpret
pub(crate) fn read_bytes(bytes: &[u8]) -> Result<Vec<u8>, CoreAudioError> {
    Ok(bytes.to_vec())
}

/// Reads a custom property's data, decoding it by the data type the property
/// declares
///
/// CoreAudio hands the caller ownership of any CoreFoundation object, so it
/// is released here
pub(crate) fn read_custom(
    data_type: CustomPropertyDataType,
    bytes: &[u8],
) -> Result<CustomValue, CoreAudioError> {
    match data_type {
        CustomPropertyDataType::CFString => read_string(bytes).map(CustomValue::String),
        CustomPropertyDataType::CFPropertyList => {
            let pointer = read_cf_pointer(bytes)
                .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::BadCustomData))?;
            let object = unsafe { CFType::wrap_under_create_rule(pointer as CFTypeRef) };
            read_property_list(&object).map(CustomValue::PropertyList)
        }
        _ => Ok(CustomValue::Raw(bytes.to_vec())),
    }
}

/// Converts a property list object into a [`PropertyList`]
///
/// Fails with [`ErrorKind::BadCustomData`] on anything a property list can't
/// hold
fn read_property_list(object: &CFType) -> Result<PropertyList, CoreAudioError> {
    let bad = || CoreAudioError::from_error_kind(ErrorKind::BadCustomData);

    if let Some(string) = object.downcast::<CFString>() {
        Ok(PropertyList::String(string.to_string()))
    } else if let Some(number) = object.downcast::<CFNumber>() {
        if unsafe { CFNumberIsFloatType(number.as_concrete_TypeRef()) } != 0 {
            number.to_f64().map(PropertyList::Float).ok_or_else(bad)
        } else {
            number.to_i64().map(PropertyList::Integer).ok_or_else(bad)
        }
    } else if let Some(boolean) = object.downcast::<CFBoolean>() {
        Ok(PropertyList::Bool(boolean.into()))
    } else if let Some(data) = object.downcast::<CFData>() {
        Ok(PropertyList::Data(data.bytes().to_vec()))
    } else if let Some(date) = object.downcast::<CFDate>() {
        Ok(PropertyList::Date(time_from_absolute(date.abs_time())))
    } else if let Some(array) = object.downcast::<CFArray>() {
        array
            .iter()
            .map(|item| read_property_list(&unsafe { CFType::wrap_under_get_rule(*item) }))
            .collect::<Result<_, _>>()
            .map(PropertyList::Array)
    } else if let Some(dictionary) = object.downcast::<CFDictionary>() {
        let (keys, values) = dictionary.get_keys_and_values();
        keys.into_iter()
            .zip(values)
            .map(|(key, value)| {
                let key = unsafe { CFType::wrap_under_get_rule(key) }
                    .downcast::<CFString>()
                    .ok_or_else(bad)?;
                let value = read_property_list(&unsafe { CFType::wrap_under_get_rule(value) })?;
                Ok((key.to_string(), value))
            })
            .collect::<Result<_, _>>()
            .map(PropertyList::Dictionary)
    } else {
        Err(bad())
    }
}

// ---- Plain structures ------------

/// The error for data that's too short, or holds a null reference
fn bad_data() -> CoreAudioError {
    CoreAudioError::from_error_kind(ErrorKind::DataConversion)
}

/// Reads a C structure from the start of `bytes`
///
/// # Safety
/// `T` must be valid for any bytes
pub(crate) unsafe fn read_struct<T: Copy>(bytes: &[u8]) -> Result<T, CoreAudioError> {
    if bytes.len() < size_of::<T>() {
        return Err(bad_data());
    }
    Ok(unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast()) })
}

/// Reads a packed array of C structures, and converts each of them
///
/// # Safety
/// `T` must be valid for any bytes
unsafe fn read_structs<T: Copy, U: From<T>>(bytes: &[u8]) -> Result<Vec<U>, CoreAudioError> {
    if !bytes.len().is_multiple_of(size_of::<T>()) {
        return Err(bad_data());
    }
    bytes
        .chunks_exact(size_of::<T>())
        .map(|chunk| unsafe { read_struct::<T>(chunk) }.map(U::from))
        .collect()
}

/// Refuses to read a property that can only be written
pub(crate) fn read_write_only<T>(_bytes: &[u8]) -> Result<T, CoreAudioError> {
    Err(CoreAudioError::from_error_kind(ErrorKind::NotReadable))
}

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

/// Reads an `AudioObjectPropertyScope` from `bytes` and converts it to a
/// [`Scope`]
pub(crate) fn read_property_scope(bytes: &[u8]) -> Result<Scope, CoreAudioError> {
    Scope::from_property_scope(read_u32(bytes)?)
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::ScopeConversion))
}

/// Reads two consecutive `u32` values, the smallest and largest, as a
/// [`SliderRange`]
pub(crate) fn read_slider_range(bytes: &[u8]) -> Result<SliderRange, CoreAudioError> {
    let [min, max]: [u32; 2] = unsafe { read_struct(bytes) }?;
    Ok(SliderRange { min, max })
}

/// Reads two consecutive `u32` values, the inputs and outputs, as
/// [`MatrixDimensions`]
pub(crate) fn read_matrix_dimensions(bytes: &[u8]) -> Result<MatrixDimensions, CoreAudioError> {
    let [inputs, outputs]: [u32; 2] = unsafe { read_struct(bytes) }?;
    Ok(MatrixDimensions { inputs, outputs })
}

/// Reads a `u32` from `bytes` and converts it to a [`VolumeTransferFunction`]
pub(crate) fn read_volume_transfer_function(
    bytes: &[u8],
) -> Result<VolumeTransferFunction, CoreAudioError> {
    read_u32(bytes).map(VolumeTransferFunction::from)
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

/// Reads an `AudioValueRange` from `bytes` and converts it to a [`BufferByteSizeRange`]
pub(crate) fn read_buffer_byte_size_range(
    bytes: &[u8],
) -> Result<BufferByteSizeRange, CoreAudioError> {
    unsafe { read_struct::<AudioValueRange>(bytes) }.map(BufferByteSizeRange::from)
}

/// Reads an `AudioObjectPropertyAddress` from `bytes` and converts it to a [`PropertyAddress`]
pub(crate) fn read_property_address(bytes: &[u8]) -> Result<PropertyAddress, CoreAudioError> {
    unsafe { read_struct::<AudioObjectPropertyAddress>(bytes) }.map(PropertyAddress::from)
}

/// Reads an `AudioTimeStamp` from `bytes` and converts it to a [`Time`]
pub(crate) fn read_time(bytes: &[u8]) -> Result<Time, CoreAudioError> {
    unsafe { read_struct::<AudioTimeStamp>(bytes) }.map(Time::from)
}

/// Reads an `AudioComponentDescription` from `bytes` and converts it to a [`ComponentDescription`]
pub(crate) fn read_component_description(
    bytes: &[u8],
) -> Result<ComponentDescription, CoreAudioError> {
    unsafe { read_struct::<AudioComponentDescription>(bytes) }.map(ComponentDescription::from)
}

/// Reads an `AudioUnitParameterHistoryInfo` from `bytes` and converts it to a [`UnitParameterHistory`]
pub(crate) fn read_unit_parameter_history(
    bytes: &[u8],
) -> Result<UnitParameterHistory, CoreAudioError> {
    unsafe { read_struct::<AudioUnitParameterHistoryInfo>(bytes) }.map(UnitParameterHistory::from)
}

/// Reads an `AUParameterMIDIMapping` from `bytes` and converts it to a [`ParameterMIDIMapping`]
pub(crate) fn read_parameter_midi_mapping(
    bytes: &[u8],
) -> Result<ParameterMIDIMapping, CoreAudioError> {
    unsafe { read_struct::<AUParameterMIDIMapping>(bytes) }.map(ParameterMIDIMapping::from)
}

/// Reads an `AudioUnitParameterValueTranslation` from `bytes` and converts it to a [`ParameterValueTranslation`]
pub(crate) fn read_parameter_value_translation(
    bytes: &[u8],
) -> Result<ParameterValueTranslation, CoreAudioError> {
    unsafe { read_struct::<AudioUnitParameterValueTranslation>(bytes) }
        .map(ParameterValueTranslation::from)
}

/// Reads an `AUVoiceIOOtherAudioDuckingConfiguration` from `bytes` and converts it to a [`DuckingConfiguration`]
pub(crate) fn read_ducking_configuration(
    bytes: &[u8],
) -> Result<DuckingConfiguration, CoreAudioError> {
    unsafe { read_struct::<AUVoiceIOOtherAudioDuckingConfiguration>(bytes) }
        .map(DuckingConfiguration::from)
}

/// Reads an `AudioUnitMeterClipping` from `bytes` and converts it to a [`MeterClipping`]
pub(crate) fn read_meter_clipping(bytes: &[u8]) -> Result<MeterClipping, CoreAudioError> {
    unsafe { read_struct::<AudioUnitMeterClipping>(bytes) }.map(MeterClipping::from)
}

/// Reads a `MixerDistanceParams` from `bytes` and converts it to a [`MixerDistanceParams`]
pub(crate) fn read_mixer_distance_params(
    bytes: &[u8],
) -> Result<MixerDistanceParams, CoreAudioError> {
    unsafe { read_struct::<RawMixerDistanceParams>(bytes) }.map(MixerDistanceParams::from)
}

/// Reads a packed array of `AudioStreamBasicDescription` values and converts each to
/// a [`StreamDescription`]
pub(crate) fn read_vec_stream_description(
    bytes: &[u8],
) -> Result<Vec<StreamDescription>, CoreAudioError> {
    unsafe { read_structs::<AudioStreamBasicDescription, _>(bytes) }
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

// ---- CoreFoundation objects ------------

/// Takes over a reference to a string, or returns `None` if it's null
unsafe fn take_string(pointer: usize) -> Option<String> {
    (pointer != 0)
        .then(|| unsafe { CFString::wrap_under_create_rule(pointer as CFStringRef) }.to_string())
}

/// Copies a string without releasing it, or returns `None` if it's null
unsafe fn copy_string(pointer: usize) -> Option<String> {
    (pointer != 0)
        .then(|| unsafe { CFString::wrap_under_get_rule(pointer as CFStringRef) }.to_string())
}

/// Reads a null-terminated string from `bytes`
pub(crate) fn read_c_string(bytes: &[u8]) -> Result<String, CoreAudioError> {
    let end = bytes.iter().position(|byte| *byte == 0);
    Ok(String::from_utf8_lossy(&bytes[..end.unwrap_or(bytes.len())]).into_owned())
}

/// Reads a `CFDataRef` from `bytes` and copies what it holds
///
/// CoreAudio hands the caller ownership of the data, so it is released here
pub(crate) fn read_data(bytes: &[u8]) -> Result<Vec<u8>, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    Ok(unsafe { CFData::wrap_under_create_rule(pointer as CFDataRef) }.to_vec())
}

/// Reads a `CFDictionaryRef`, or any other property list, from `bytes`
///
/// CoreAudio hands the caller ownership of the object, so it is released here
pub(crate) fn read_dictionary(bytes: &[u8]) -> Result<PropertyList, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    read_property_list(&unsafe { CFType::wrap_under_create_rule(pointer as CFTypeRef) })
}

/// Reads a `CFURLRef` from `bytes` and returns it as text
///
/// CoreAudio hands the caller ownership of the URL, so it is released here
pub(crate) fn read_url(bytes: &[u8]) -> Result<String, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    let url = unsafe { CFURL::wrap_under_create_rule(pointer as CFURLRef) };
    Ok(url.get_string().to_string())
}

/// Reads a `CFRunLoopRef` from `bytes`, which is null if the HAL uses its own
/// thread
///
/// The HAL keeps its reference, so it isn't released here
pub(crate) fn read_run_loop(bytes: &[u8]) -> Result<Option<CFRunLoop>, CoreAudioError> {
    let pointer: usize = unsafe { read_struct(bytes) }?;
    Ok((pointer != 0).then(|| unsafe { CFRunLoop::wrap_under_get_rule(pointer as CFRunLoopRef) }))
}

/// Reads an `os_workgroup_t` from `bytes`
///
/// CoreAudio hands the caller ownership of the workgroup, so it is released
/// when the [`OSWorkgroup`] is dropped
pub(crate) fn read_os_workgroup(bytes: &[u8]) -> Result<OSWorkgroup, CoreAudioError> {
    let pointer: usize = unsafe { read_struct(bytes) }?;
    NonNull::new(pointer as *mut c_void)
        .map(|workgroup| unsafe { OSWorkgroup::from_owned(workgroup) })
        .ok_or_else(bad_data)
}

// ---- Translations ------------

/// Reads an `AudioValueTranslation` made by one of the translation encoders,
/// using `input` and `output` on the memory it points to
///
/// The encoders put that memory right behind the structure, in the same
/// allocation, so `bytes` has to be the buffer they made
fn read_translation<I, O>(
    bytes: &[u8],
    input: unsafe fn(*const u8) -> Option<I>,
    output: unsafe fn(*const u8) -> Option<O>,
) -> Result<ValueTranslation<I, O>, CoreAudioError> {
    let raw: RawTranslation = unsafe { read_struct(bytes) }?;

    // Null if the property was read without a translation to fill in
    if raw.input == 0 || raw.output == 0 {
        return Err(bad_data());
    }

    // The output first, since it's only an object if the call succeeded
    let output = unsafe { output(raw.output as *const u8) };
    let input = unsafe { input(raw.input as *const u8) }.ok_or_else(bad_data)?;
    Ok(ValueTranslation::translated(input, output))
}

/// Reads the number `pointer` points to
unsafe fn number_at(pointer: *const u8) -> Option<u32> {
    Some(unsafe { pointer.cast::<u32>().read_unaligned() })
}

/// Takes over the `CFStringRef` that `pointer` points to
unsafe fn string_at(pointer: *const u8) -> Option<String> {
    unsafe { take_string(pointer.cast::<usize>().read_unaligned()) }
}

/// Copies the C string `pointer` points to, which has room for
/// [`C_STRING_CAPACITY`] bytes
unsafe fn c_string_at(pointer: *const u8) -> Option<String> {
    read_c_string(unsafe { std::slice::from_raw_parts(pointer, C_STRING_CAPACITY) }).ok()
}

/// Reads a translation from an ID to a `CFStringRef`
pub(crate) fn read_id_to_string_translation(
    bytes: &[u8],
) -> Result<ValueTranslation<u32, String>, CoreAudioError> {
    read_translation(bytes, number_at, string_at)
}

/// Reads a translation from an ID to a C string
pub(crate) fn read_id_to_c_string_translation(
    bytes: &[u8],
) -> Result<ValueTranslation<u32, String>, CoreAudioError> {
    read_translation(bytes, number_at, c_string_at)
}

/// Reads a translation from an ID to another
pub(crate) fn read_id_to_id_translation(
    bytes: &[u8],
) -> Result<ValueTranslation<u32, u32>, CoreAudioError> {
    read_translation(bytes, number_at, number_at)
}

/// Reads a translation from a `CFStringRef` to an object's ID
///
/// An ID of `0` means there's no such object
pub(crate) fn read_string_to_id_translation(
    bytes: &[u8],
) -> Result<ValueTranslation<String, AudioObjectID>, CoreAudioError> {
    read_translation(bytes, string_at, |pointer| {
        unsafe { number_at(pointer) }.filter(|id| *id != 0)
    })
}

/// Reads an `AudioHardwareIOProcStreamUsage`: the IO proc, a count, then
/// whether each stream is used
pub(crate) fn read_io_proc_stream_usage(bytes: &[u8]) -> Result<IOProcStreamUsage, CoreAudioError> {
    let proc: usize = unsafe { read_struct(bytes) }?;
    let count = read_u32(bytes.get(8..12).ok_or_else(bad_data)?)? as usize;
    let streams = bytes[12..]
        .chunks_exact(size_of::<u32>())
        .take(count)
        .map(read_bool)
        .collect::<Result<_, _>>()?;
    Ok(IOProcStreamUsage::from_raw(proc, streams))
}

// ---- Audio Unit structures with references ------------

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::property_list_object;
    use std::{
        collections::BTreeMap,
        time::{Duration, SystemTime},
    };

    /// Every kind of property list value survives being built into
    /// CoreFoundation objects and read back
    #[test]
    fn property_list_round_trip() {
        let list = PropertyList::Dictionary(BTreeMap::from([
            (
                "string".to_string(),
                PropertyList::String("0.3.0".to_string()),
            ),
            ("integer".to_string(), PropertyList::Integer(-96000)),
            ("float".to_string(), PropertyList::Float(96000.5)),
            ("true".to_string(), PropertyList::Bool(true)),
            ("false".to_string(), PropertyList::Bool(false)),
            ("data".to_string(), PropertyList::Data(vec![0, 1, 2, 255])),
            (
                "date".to_string(),
                PropertyList::Date(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000)),
            ),
            (
                "array".to_string(),
                PropertyList::Array(vec![
                    PropertyList::Integer(1),
                    PropertyList::Array(Vec::new()),
                    PropertyList::Dictionary(BTreeMap::new()),
                ]),
            ),
        ]));

        let object = property_list_object(&list);
        assert_eq!(read_property_list(&object).unwrap(), list);
    }

    /// A CoreFoundation value that can't be in a property list is refused
    #[test]
    fn property_list_rejects_other_types() {
        let url = CFURL::from_path("/", true).unwrap().into_CFType();
        assert!(matches!(
            read_property_list(&url).unwrap_err().kind(),
            ErrorKind::BadCustomData
        ));
    }
}
