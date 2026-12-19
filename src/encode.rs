//! Encoders: turn Rust values into the raw bytes CoreAudio takes when writing a property

#![allow(unsafe_code)]

use crate::{
    data_types::*,
    errors::{CoreAudioError, ErrorKind},
    property::Qualifier,
    raw::IntoRaw,
    run_loop::RunLoop,
    workgroup::OSWorkgroup,
};
use core_foundation::{
    array::CFArray,
    base::{CFType, TCFType},
    boolean::CFBoolean,
    data::CFData,
    date::CFDate,
    dictionary::CFDictionary,
    number::CFNumber,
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
use std::{
    mem::offset_of,
    path::{Path, PathBuf},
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
    Qualifier::from_bytes(value_range_bytes(value.into_raw()))
}

/// Serialises a [`DBRange`] as an `AudioValueRange`
pub(crate) fn encode_db_range(value: DBRange) -> Qualifier {
    Qualifier::from_bytes(value_range_bytes(value.into_raw()))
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
            .flat_map(|range| value_range_bytes(range.into_raw()))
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
                let raw: AudioStreamRangedDescription = description.into_raw();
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
    let asbd: AudioStreamBasicDescription = value.into_raw();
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
                let raw: AudioServerPlugInCustomPropertyInfo = info.into_raw();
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
pub(crate) fn structs_bytes<T, U: IntoRaw<T>>(values: Vec<U>) -> Vec<u8> {
    let mut bytes = vec![0u8; values.len() * size_of::<T>()];
    for (chunk, value) in bytes.chunks_exact_mut(size_of::<T>()).zip(values) {
        unsafe { std::ptr::write_unaligned(chunk.as_mut_ptr().cast(), value.into_raw()) };
    }
    bytes
}

/// Serialises a [`Scope`] as the `AudioObjectPropertyScope` it stands for
pub(crate) fn encode_property_scope(value: Scope) -> Qualifier {
    encode_u32(value.property_scope())
}

/// Serialises a [`SliderRange`] as two consecutive native-endian `u32` values
pub(crate) fn encode_slider_range(value: SliderRange) -> Qualifier {
    encode_vec_u32(vec![value.min, value.max])
}

/// Serialises a [`VolumeTransferFunction`] as a native-endian `u32`
pub(crate) fn encode_volume_transfer_function(value: VolumeTransferFunction) -> Qualifier {
    encode_u32(value.into())
}

/// Serialises a [`BufferByteSizeRange`] as an `AudioValueRange`
pub(crate) fn encode_buffer_byte_size_range(value: BufferByteSizeRange) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioValueRange>(value.into_raw()))
}

/// Serialises a [`PropertyAddress`] as an `AudioObjectPropertyAddress`
pub(crate) fn encode_property_address(value: PropertyAddress) -> Qualifier {
    Qualifier::from_bytes(struct_bytes::<AudioObjectPropertyAddress>(value.into_raw()))
}

/// Serialises a packed array of [`StreamDescription`] as
/// `AudioStreamBasicDescription`s
pub(crate) fn encode_vec_stream_description(value: Vec<StreamDescription>) -> Qualifier {
    Qualifier::from_bytes(structs_bytes::<AudioStreamBasicDescription, _>(value))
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

/// Encodes a [`PropertyList`] as the CoreFoundation object it stands for
pub(crate) fn encode_dictionary(value: PropertyList) -> Qualifier {
    Qualifier::from_object(property_list_object(&value))
}

/// Encodes a run loop as a `CFRunLoopRef`, or a null reference for `None`
pub(crate) fn encode_run_loop(value: Option<RunLoop>) -> Qualifier {
    match value {
        Some(run_loop) => Qualifier::holding(struct_bytes(run_loop.as_ptr() as usize), run_loop),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read::*;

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

        for scope in [Scope::Global, Scope::Input, Scope::PlayThrough] {
            let bytes = encode_property_scope(scope).bytes;
            assert_eq!(read_property_scope(&bytes).unwrap(), scope);
        }
    }
}
