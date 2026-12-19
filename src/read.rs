//! Readers: turn the raw bytes CoreAudio returns for a property into Rust values

#![allow(unsafe_code)]

use crate::{
    data_types::*,
    encode::{C_STRING_CAPACITY, RawTranslation},
    errors::{CoreAudioError, ErrorKind},
    raw::FromRaw,
    run_loop::RunLoop,
    workgroup::OSWorkgroup,
};
use core_foundation::{
    ConcreteCFType,
    array::CFArray,
    base::{CFType, CFTypeRef, TCFType},
    boolean::CFBoolean,
    data::CFData,
    date::CFDate,
    dictionary::CFDictionary,
    number::{CFNumber, CFNumberIsFloatType},
    string::CFString,
    url::CFURL,
};
use objc2_core_audio::{
    AudioObjectID, AudioObjectPropertyAddress, AudioServerPlugInCustomPropertyInfo,
    AudioStreamRangedDescription,
};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioValueRange,
};
use std::{ffi::c_void, mem::offset_of, path::PathBuf, ptr::NonNull};

/// Reads a variable-length `AudioChannelLayout` from `bytes`
pub(crate) fn read_channel_layout(bytes: &[u8]) -> Result<ChannelLayout, CoreAudioError> {
    ChannelLayout::from_bytes(bytes)
}

/// The first `N` bytes of `bytes`, or an error of `kind` if there are fewer
fn leading<const N: usize>(bytes: &[u8], kind: ErrorKind) -> Result<[u8; N], CoreAudioError> {
    bytes
        .first_chunk()
        .copied()
        .ok_or_else(|| CoreAudioError::from_error_kind(kind))
}

/// Reads a `CFStringRef` from `bytes` and converts it to a Rust `String`
///
/// CoreAudio hands the caller ownership of the string, so it is released here
pub(crate) fn read_string(bytes: &[u8]) -> Result<String, CoreAudioError> {
    read_cf_pointer(bytes)
        .and_then(|pointer| unsafe { take_string(pointer) })
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))
}

/// Reads a `u32` from `bytes` and returns `true` if it is non-zero
pub(crate) fn read_bool(bytes: &[u8]) -> Result<bool, CoreAudioError> {
    let value = u32::from_ne_bytes(leading(bytes, ErrorKind::BoolConversion)?) != 0;

    Ok(value)
}

/// Reads an `f64` from `bytes` in native byte order
pub(crate) fn read_f64(bytes: &[u8]) -> Result<f64, CoreAudioError> {
    let value = f64::from_ne_bytes(leading(bytes, ErrorKind::FPConversion)?);

    Ok(value)
}

/// Reads a `u32` from `bytes` in native byte order
pub(crate) fn read_u32(bytes: &[u8]) -> Result<u32, CoreAudioError> {
    let value = u32::from_ne_bytes(leading(bytes, ErrorKind::U32Conversion)?);

    Ok(value)
}

/// Reads an `i32` from `bytes` in native byte order
pub(crate) fn read_i32(bytes: &[u8]) -> Result<i32, CoreAudioError> {
    let value = i32::from_ne_bytes(leading(bytes, ErrorKind::I32Conversion)?);

    Ok(value)
}

/// Reads a single `AudioObjectID` (`u32`) from `bytes`
pub(crate) fn read_audio_object_id(bytes: &[u8]) -> Result<AudioObjectID, CoreAudioError> {
    let value = u32::from_ne_bytes(leading(bytes, ErrorKind::AudioObjectIdConversion)?);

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

    Ok(StreamDescription::from_raw(asbd))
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

    Ok(BufferFrameSizeRange::from_raw(range))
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
            SampleRateRange::from_raw(std::ptr::read(chunk.as_ptr() as *const AudioValueRange))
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
            StreamRangedDescription::from_raw(std::ptr::read(
                chunk.as_ptr() as *const AudioStreamRangedDescription
            ))
        })
        .collect())
}

/// Reads an `f32` from `bytes` in native byte order
pub(crate) fn read_f32(bytes: &[u8]) -> Result<f32, CoreAudioError> {
    let value = f32::from_ne_bytes(leading(bytes, ErrorKind::FPConversion)?);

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

    Ok(DBRange::from_raw(unsafe {
        std::ptr::read(bytes.as_ptr() as *const AudioValueRange)
    }))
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
pub(crate) fn read_cf_pointer(bytes: &[u8]) -> Option<usize> {
    let pointer = usize::from_ne_bytes(bytes.try_into().ok()?);
    (pointer != 0).then_some(pointer)
}

/// Reads a `CFURLRef` from `bytes` and converts it to a file system path
///
/// CoreAudio hands the caller ownership of the URL, so it is released here
pub(crate) fn read_path(bytes: &[u8]) -> Result<PathBuf, CoreAudioError> {
    read_cf_pointer(bytes)
        .and_then(|pointer| unsafe { take_object::<CFURL>(pointer) })
        .and_then(|url| url.to_path())
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))
}

/// Reads a `CFArrayRef` of `CFString`s from `bytes` and converts it to a
/// `Vec<String>`
///
/// CoreAudio hands the caller ownership of the array, so it is released here
pub(crate) fn read_vec_string(bytes: &[u8]) -> Result<Vec<String>, CoreAudioError> {
    read_cf_pointer(bytes)
        .and_then(|pointer| unsafe { take_object::<CFArray>(pointer) })
        .and_then(|array| {
            array
                .iter()
                .map(|string| unsafe { copy_string(*string as usize) })
                .collect()
        })
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::CFStringConversion))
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
            CustomPropertyInfo::from_raw(std::ptr::read_unaligned(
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
pub(crate) fn bad_data() -> CoreAudioError {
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
pub(crate) unsafe fn read_structs<T: Copy, U: FromRaw<T>>(
    bytes: &[u8],
) -> Result<Vec<U>, CoreAudioError> {
    if !bytes.len().is_multiple_of(size_of::<T>()) {
        return Err(bad_data());
    }
    bytes
        .chunks_exact(size_of::<T>())
        .map(|chunk| unsafe { read_struct::<T>(chunk) }.map(U::from_raw))
        .collect()
}

/// Refuses to read a property that can only be written
pub(crate) fn read_write_only<T>(_bytes: &[u8]) -> Result<T, CoreAudioError> {
    Err(CoreAudioError::from_error_kind(ErrorKind::NotReadable))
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

/// Reads a `u32` from `bytes` and converts it to a [`VolumeTransferFunction`]
pub(crate) fn read_volume_transfer_function(
    bytes: &[u8],
) -> Result<VolumeTransferFunction, CoreAudioError> {
    read_u32(bytes).map(VolumeTransferFunction::from)
}

/// Reads an `AudioValueRange` from `bytes` and converts it to a [`BufferByteSizeRange`]
pub(crate) fn read_buffer_byte_size_range(
    bytes: &[u8],
) -> Result<BufferByteSizeRange, CoreAudioError> {
    unsafe { read_struct::<AudioValueRange>(bytes) }.map(BufferByteSizeRange::from_raw)
}

/// Reads an `AudioObjectPropertyAddress` from `bytes` and converts it to a [`PropertyAddress`]
pub(crate) fn read_property_address(bytes: &[u8]) -> Result<PropertyAddress, CoreAudioError> {
    unsafe { read_struct::<AudioObjectPropertyAddress>(bytes) }.map(PropertyAddress::from_raw)
}

/// Reads a packed array of `AudioStreamBasicDescription` values and converts each to
/// a [`StreamDescription`]
pub(crate) fn read_vec_stream_description(
    bytes: &[u8],
) -> Result<Vec<StreamDescription>, CoreAudioError> {
    unsafe { read_structs::<AudioStreamBasicDescription, _>(bytes) }
}

// ---- CoreFoundation objects ------------

/// Takes over a reference to an object, or returns `None` if it's null or isn't
/// a `T`
///
/// An object of another type isn't what the property is meant to return, so
/// there's no telling who owns it, and it's left alone
///
/// # Safety
/// `pointer` must be null or point to an object, and the caller gives up its
/// reference if it's a `T`
pub(crate) unsafe fn take_object<T: ConcreteCFType>(pointer: usize) -> Option<T> {
    let object = unsafe { copy_object(pointer) }?;
    // Balances the reference that was handed over, as `object` has its own
    drop(unsafe { CFType::wrap_under_create_rule(pointer as CFTypeRef) });
    Some(object)
}

/// Adds a reference to an object, or returns `None` if it's null or isn't a `T`
///
/// # Safety
/// `pointer` must be null or point to an object
pub(crate) unsafe fn copy_object<T: ConcreteCFType>(pointer: usize) -> Option<T> {
    (pointer != 0)
        .then(|| unsafe { CFType::wrap_under_get_rule(pointer as CFTypeRef) })?
        .downcast_into()
}

/// Takes over a reference to a string, or returns `None` if it's null or isn't
/// one
pub(crate) unsafe fn take_string(pointer: usize) -> Option<String> {
    unsafe { take_object::<CFString>(pointer) }.map(|string| string.to_string())
}

/// Copies a string without releasing it, or returns `None` if it's null or isn't
/// one
pub(crate) unsafe fn copy_string(pointer: usize) -> Option<String> {
    unsafe { copy_object::<CFString>(pointer) }.map(|string| string.to_string())
}

/// Reads a null-terminated string from `bytes`
pub(crate) fn read_c_string(bytes: &[u8]) -> Result<String, CoreAudioError> {
    let end = bytes.iter().position(|byte| *byte == 0);
    Ok(String::from_utf8_lossy(&bytes[..end.unwrap_or(bytes.len())]).into_owned())
}

/// Reads a `CFDictionaryRef`, or any other property list, from `bytes`
///
/// CoreAudio hands the caller ownership of the object, so it is released here
pub(crate) fn read_dictionary(bytes: &[u8]) -> Result<PropertyList, CoreAudioError> {
    let pointer = read_cf_pointer(bytes).ok_or_else(bad_data)?;
    read_property_list(&unsafe { CFType::wrap_under_create_rule(pointer as CFTypeRef) })
}

/// Reads a `CFRunLoopRef` from `bytes`, which is null if the HAL uses its own
/// thread
///
/// The HAL keeps its reference, so it isn't released here
pub(crate) fn read_run_loop(bytes: &[u8]) -> Result<Option<RunLoop>, CoreAudioError> {
    let pointer: usize = unsafe { read_struct(bytes) }?;
    Ok(NonNull::new(pointer as *mut c_void).map(|run_loop| unsafe { RunLoop::retain(run_loop) }))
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
        .as_chunks::<{ size_of::<u32>() }>()
        .0
        .iter()
        .take(count)
        .map(|chunk| read_bool(chunk))
        .collect::<Result<_, _>>()?;
    Ok(IOProcStreamUsage::from_raw(proc, streams))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::property_list_object;
    use std::{
        collections::BTreeMap,
        time::{Duration, SystemTime},
    };

    /// Data that's too short is an error rather than a panic
    #[test]
    fn short_data() {
        for length in 0..4 {
            let bytes = vec![0; length];
            assert!(read_u32(&bytes).is_err());
            assert!(read_i32(&bytes).is_err());
            assert!(read_f32(&bytes).is_err());
            assert!(read_bool(&bytes).is_err());
            assert!(read_audio_object_id(&bytes).is_err());
            assert!(read_buffer_list_channels(&bytes).is_err());
        }
        assert!(read_f64(&[0; 7]).is_err());
    }

    /// An object of the wrong type is an error, and isn't released
    #[test]
    fn wrong_object() {
        let number = CFNumber::from(5_000_000_000_i64);
        let bytes = (number.as_CFTypeRef() as usize).to_ne_bytes();
        let count = number.retain_count();

        assert!(read_string(&bytes).is_err());
        assert!(read_path(&bytes).is_err());
        assert!(read_vec_string(&bytes).is_err());
        assert_eq!(number.retain_count(), count);

        // The right type is released
        let string = CFString::new("a string too long to fit inside of a pointer");
        let bytes = (string.as_CFTypeRef() as usize).to_ne_bytes();
        std::mem::forget(string.clone());
        let count = string.retain_count();
        assert_eq!(read_string(&bytes).unwrap(), string.to_string());
        assert_eq!(string.retain_count(), count - 1);
    }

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
