//! # coreaudio
//!
//! A safe, idiomatic Rust wrapper around the macOS CoreAudio Hardware Abstraction Layer (HAL)
//!
//! This crate models the CoreAudio object hierarchy — system, devices, and streams — as
//! generic [`AudioObject<T>`] types, where the type parameter determines which properties
//! and operations are available
//! Properties carry compile-time metadata encoding their value type, access
//! mode (read-only vs read-write), and whether they support listeners, so
//! invalid operations are caught at compile time rather than at runtime
//!
//! ## Core concepts
//!
//! - **[`AudioObject<System>`]** is the entry point
//!   Use it to enumerate devices or query system-wide audio state
//! - **[`AudioObject<Device>`]** represents a single audio device
//!   Read and write properties like sample rate and buffer size, enumerate
//!   streams, or register IO procs for audio rendering
//! - **[`AudioObject<Stream>`]** represents an individual stream on a device
//!   Inspect its virtual/physical format, direction, and latency
//! - **[`AudioObject<Process>`]** represents a process using CoreAudio (macOS 14.2+)
//!   List them with `processes()` and read their PID, bundle ID and running state
//! - **[`DeviceAggregateDevice`]** combines several devices into one that is read and
//!   written through a single IO proc
//!   With the `process-tap` feature, `ProcessTap` captures an app's audio and an
//!   [`AppTapAggregateDevice`] makes it readable
//! - **[`Property`] constants** (e.g. [`DEVICE_NAME`], [`DEVICE_NOMINAL_SAMPLE_RATE`])
//!   are passed to `get_property`, `set_property`, and `add_listener`
//!   The type system enforces that you can only write to read-write properties
//!   and only listen to listenable ones
//! - **[`PropertyListener`]** watches a property for changes, offering non-blocking,
//!   blocking, and timeout-based polling
//! - **[`StatelessPropertyListener`]** only reports that a property changed, without
//!   the cost of reading its new value
//! - **[`CallbackListener`]** watches a property and hands every change straight
//!   to a closure, so nothing has to wait on a thread for it
//! - **[`IOProc`]** wraps a CoreAudio I/O procedure, letting you register an audio
//!   render callback and control playback
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use coreaudio::{AudioObject, System, Scope, DEVICE_NAME};
//!
//! let system = AudioObject::<System>::default();
//! let devices = system.devices_with_scope(Scope::Output)?;
//!
//! for device in &devices {
//!     let name: String = device.get_property(DEVICE_NAME)?;
//!     println!("{}", name);
//! }
//! # Ok::<(), coreaudio::CoreAudioError>(())
//! ```

#![cfg(target_os = "macos")]

// ---- Modules ------------
#[cfg(feature = "process-tap")]
pub mod app_tap_aggregate;
pub mod data_types;
pub mod device_aggregate;
pub(crate) mod encode;
pub mod errors;
pub mod format;
pub mod io_proc;
pub mod listener;
pub mod object;
pub mod property;
pub(crate) mod read;
#[cfg(feature = "process-tap")]
pub mod tap;
pub mod traits;

// ---- Re-exports ------------

// Data types
pub use data_types::{
    AACFormat, BufferFrameSizeRange, ChannelDescription, ChannelLabel, ChannelLayout,
    ChannelLayoutTag, ChannelPair, ClockAlgorithm, CustomPropertyDataType, CustomPropertyInfo,
    CustomValue, DBRange, FormatFlags, FormatId, HogMode, PowerHint, PropertyList, SMPTETime,
    SMPTETimeKind, SMPTETimeStatus, SampleEncoding, SampleFormat, SampleRateRange, Scope,
    StreamDescription, StreamRangedDescription, TerminalType, Time, TimeFlags, TransportType,
};

// Errors
pub use errors::{CoreAudioError, ErrorKind};

// Channel layout queries
pub use format::{
    channel_name, channel_short_name, layout_for_tag, layout_name, layout_simple_name,
};

// Objects
pub use object::{
    AudioBox, AudioObject, Clock, Device, Global, Plugin, Process, Stream, System, Tap, Unit,
};

// Aggregate devices
#[cfg(feature = "process-tap")]
pub use app_tap_aggregate::AppTapAggregateDevice;
pub use device_aggregate::DeviceAggregateDevice;

// Process taps
#[cfg(feature = "process-tap")]
pub use tap::{ProcessTap, TapMute};

// Listener
pub use listener::{
    CallbackListener, CustomCallbackListener, PropertyListener, StatelessPropertyListener,
};

// IO Proc
pub use io_proc::{AudioBuffer, IOProc};

// Property type and markers
pub use property::{
    Listenable, NeedBoth, NeedElement, NeedQualifier, NoExtra, Property, Qualifier, ReadOnly,
    ReadWrite, Silent,
};

// Traits
pub use traits::{
    CanListen, HasAllData, IntoQualifierBytes, MissingElement, MissingQualifier, Object,
    ObjectCompatibleWith, ValidSampleRates, Writeable,
};

// Property constants — AudioObject (global)
pub use property::{
    OBJECT_BASE_CLASS, OBJECT_CLASS, OBJECT_CREATOR, OBJECT_CUSTOM_PROPERTY_INFO_LIST,
    OBJECT_ELEMENT_CATEGORY_NAME, OBJECT_ELEMENT_NAME, OBJECT_ELEMENT_NUMBER_NAME,
    OBJECT_FIRMWARE_VERSION, OBJECT_IDENTIFY, OBJECT_MANUFACTURER, OBJECT_MODEL_NAME, OBJECT_NAME,
    OBJECT_OWNED_OBJECTS, OBJECT_OWNER, OBJECT_SERIAL_NUMBER,
};

// Property constants — Device
pub use property::{
    DEVICE_ACTUAL_SAMPLE_RATE, DEVICE_AVAILABLE_SAMPLE_RATES, DEVICE_BUFFER_FRAME_SIZE,
    DEVICE_BUFFER_FRAME_SIZE_RANGE, DEVICE_CAN_BE_DEFAULT, DEVICE_CAN_BE_DEFAULT_SYSTEM,
    DEVICE_CHANNEL_NOMINAL_LINE_LEVEL, DEVICE_CHANNEL_NOMINAL_LINE_LEVEL_NAME,
    DEVICE_CHANNEL_NOMINAL_LINE_LEVELS, DEVICE_CLIP_LIGHT, DEVICE_CLOCK_ALGORITHM,
    DEVICE_CLOCK_DEVICE, DEVICE_CLOCK_DOMAIN, DEVICE_CLOCK_IS_STABLE, DEVICE_CLOCK_SOURCE,
    DEVICE_CLOCK_SOURCE_KIND, DEVICE_CLOCK_SOURCE_NAME, DEVICE_CLOCK_SOURCES,
    DEVICE_CONFIGURATION_APPLICATION, DEVICE_CONTROL_LIST, DEVICE_DATA_SOURCE,
    DEVICE_DATA_SOURCE_KIND, DEVICE_DATA_SOURCE_NAME, DEVICE_DATA_SOURCES, DEVICE_GLOBAL_MUTE,
    DEVICE_GLOBAL_VOLUME_SCALAR, DEVICE_HAS_CHANGED, DEVICE_HIGH_PASS_FILTER_SETTING,
    DEVICE_HIGH_PASS_FILTER_SETTING_NAME, DEVICE_HIGH_PASS_FILTER_SETTINGS, DEVICE_HOG_MODE,
    DEVICE_ICON, DEVICE_INPUT_CAN_BE_DEFAULT, DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL,
    DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME, DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVELS,
    DEVICE_INPUT_CLIP_LIGHT, DEVICE_INPUT_DATA_SOURCE, DEVICE_INPUT_DATA_SOURCE_KIND,
    DEVICE_INPUT_DATA_SOURCE_NAME, DEVICE_INPUT_DATA_SOURCES, DEVICE_INPUT_ELEMENT_CATEGORY_NAME,
    DEVICE_INPUT_ELEMENT_NAME, DEVICE_INPUT_ELEMENT_NUMBER_NAME,
    DEVICE_INPUT_HIGH_PASS_FILTER_SETTING, DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME,
    DEVICE_INPUT_HIGH_PASS_FILTER_SETTINGS, DEVICE_INPUT_JACK_IS_CONNECTED, DEVICE_INPUT_LATENCY,
    DEVICE_INPUT_LISTENBACK, DEVICE_INPUT_MUTE, DEVICE_INPUT_PHANTOM_POWER,
    DEVICE_INPUT_PHASE_INVERT, DEVICE_INPUT_PREFERRED_CHANNELS_FOR_STEREO, DEVICE_INPUT_SOLO,
    DEVICE_INPUT_STEREO_PAN, DEVICE_INPUT_STEREO_PAN_CHANNELS, DEVICE_INPUT_STREAM_CONFIGURATION,
    DEVICE_INPUT_TALKBACK, DEVICE_INPUT_VOLUME_DECIBELS, DEVICE_INPUT_VOLUME_DECIBELS_TO_SCALAR,
    DEVICE_INPUT_VOLUME_RANGE_DECIBELS, DEVICE_INPUT_VOLUME_SCALAR,
    DEVICE_INPUT_VOLUME_SCALAR_TO_DECIBELS, DEVICE_IO_CYCLE_USAGE, DEVICE_IO_STOPPED_ABNORMALLY,
    DEVICE_IS_ALIVE, DEVICE_IS_HIDDEN, DEVICE_IS_RUNNING, DEVICE_IS_RUNNING_SOMEWHERE,
    DEVICE_JACK_IS_CONNECTED, DEVICE_LISTENBACK, DEVICE_MODEL_UID, DEVICE_NAME,
    DEVICE_NOMINAL_SAMPLE_RATE, DEVICE_OUTPUT_CAN_BE_DEFAULT,
    DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL, DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME,
    DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVELS, DEVICE_OUTPUT_CLIP_LIGHT, DEVICE_OUTPUT_DATA_SOURCE,
    DEVICE_OUTPUT_DATA_SOURCE_KIND, DEVICE_OUTPUT_DATA_SOURCE_NAME, DEVICE_OUTPUT_DATA_SOURCES,
    DEVICE_OUTPUT_ELEMENT_CATEGORY_NAME, DEVICE_OUTPUT_ELEMENT_NAME,
    DEVICE_OUTPUT_ELEMENT_NUMBER_NAME, DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING,
    DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME, DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTINGS,
    DEVICE_OUTPUT_JACK_IS_CONNECTED, DEVICE_OUTPUT_LATENCY, DEVICE_OUTPUT_LISTENBACK,
    DEVICE_OUTPUT_MUTE, DEVICE_OUTPUT_PHASE_INVERT, DEVICE_OUTPUT_PREFERRED_CHANNELS_FOR_STEREO,
    DEVICE_OUTPUT_SOLO, DEVICE_OUTPUT_STEREO_PAN, DEVICE_OUTPUT_STEREO_PAN_CHANNELS,
    DEVICE_OUTPUT_STREAM_CONFIGURATION, DEVICE_OUTPUT_SUB_MUTE, DEVICE_OUTPUT_SUB_VOLUME_DECIBELS,
    DEVICE_OUTPUT_SUB_VOLUME_DECIBELS_TO_SCALAR, DEVICE_OUTPUT_SUB_VOLUME_RANGE_DECIBELS,
    DEVICE_OUTPUT_SUB_VOLUME_SCALAR, DEVICE_OUTPUT_SUB_VOLUME_SCALAR_TO_DECIBELS,
    DEVICE_OUTPUT_TALKBACK, DEVICE_OUTPUT_VOLUME_DECIBELS, DEVICE_OUTPUT_VOLUME_DECIBELS_TO_SCALAR,
    DEVICE_OUTPUT_VOLUME_RANGE_DECIBELS, DEVICE_OUTPUT_VOLUME_SCALAR,
    DEVICE_OUTPUT_VOLUME_SCALAR_TO_DECIBELS, DEVICE_PHANTOM_POWER, DEVICE_PHASE_INVERT,
    DEVICE_PLAY_THRU, DEVICE_PLAY_THRU_DESTINATION, DEVICE_PLAY_THRU_DESTINATION_NAME,
    DEVICE_PLAY_THRU_DESTINATIONS, DEVICE_PLAY_THRU_SOLO, DEVICE_PLAY_THRU_STEREO_PAN,
    DEVICE_PLAY_THRU_STEREO_PAN_CHANNELS, DEVICE_PLAY_THRU_VOLUME_DECIBELS,
    DEVICE_PLAY_THRU_VOLUME_DECIBELS_TO_SCALAR, DEVICE_PLAY_THRU_VOLUME_RANGE_DECIBELS,
    DEVICE_PLAY_THRU_VOLUME_SCALAR, DEVICE_PLAY_THRU_VOLUME_SCALAR_TO_DECIBELS, DEVICE_PLUGIN,
    DEVICE_PREFERRED_CHANNEL_LAYOUT_INPUT, DEVICE_PREFERRED_CHANNEL_LAYOUT_OUTPUT,
    DEVICE_PREFERRED_CHANNELS_FOR_STEREO, DEVICE_PROCESS_MUTE, DEVICE_PROCESSOR_OVERLOAD,
    DEVICE_RELATED_DEVICES, DEVICE_SAFETY_OFFSET_INPUT, DEVICE_SAFETY_OFFSET_OUTPUT, DEVICE_SOLO,
    DEVICE_STEREO_PAN, DEVICE_STEREO_PAN_CHANNELS, DEVICE_SUB_MUTE, DEVICE_SUB_VOLUME_DECIBELS,
    DEVICE_SUB_VOLUME_DECIBELS_TO_SCALAR, DEVICE_SUB_VOLUME_RANGE_DECIBELS,
    DEVICE_SUB_VOLUME_SCALAR, DEVICE_SUB_VOLUME_SCALAR_TO_DECIBELS, DEVICE_TALKBACK,
    DEVICE_TRANSPORT_TYPE, DEVICE_UID, DEVICE_USES_VARIABLE_BUFFER_FRAME_SIZES,
    DEVICE_VOICE_ACTIVITY_DETECTION_ENABLE, DEVICE_VOICE_ACTIVITY_DETECTION_STATE,
    DEVICE_VOLUME_DECIBELS, DEVICE_VOLUME_DECIBELS_TO_SCALAR, DEVICE_VOLUME_RANGE_DECIBELS,
    DEVICE_VOLUME_SCALAR_TO_DECIBELS, DEVICE_WANTS_CONTROLS_RESTORED,
    DEVICE_WANTS_STREAM_FORMATS_RESTORED, DEVICE_ZERO_TIME_STAMP_PERIOD,
};

// Property constants — Aggregate and end point devices
pub use property::{
    AGGREGATE_ACTIVE_SUB_DEVICE_LIST, AGGREGATE_CLOCK_DEVICE, AGGREGATE_FULL_SUB_DEVICE_LIST,
    AGGREGATE_MAIN_SUB_DEVICE, AGGREGATE_SUB_TAP_LIST, AGGREGATE_TAP_LIST, END_POINT_IS_PRIVATE,
    END_POINT_LIST,
};

// Property constants — Stream
pub use property::{
    STARTING_CHANNEL, STREAM_AVAILABLE_PHYSICAL_FORMATS, STREAM_AVAILABLE_VIRTUAL_FORMATS,
    STREAM_DIRECTION, STREAM_IS_ACTIVE, STREAM_LATENCY, STREAM_NAME, STREAM_PHYSICAL_FORMAT,
    STREAM_VIRTUAL_FORMAT, TERMINAL_TYPE,
};

// Property constants — System
pub use property::{
    SYSTEM_BOX_LIST, SYSTEM_CLOCK_DEVICE_LIST, SYSTEM_DEFAULT_INPUT, SYSTEM_DEFAULT_OUTPUT,
    SYSTEM_DEFAULT_SYSTEM_OUTPUT, SYSTEM_DEVICES, SYSTEM_HOG_MODE_IS_ALLOWED,
    SYSTEM_IS_INITING_OR_EXITING, SYSTEM_MIX_STEREO_TO_MONO, SYSTEM_NAME, SYSTEM_PLUGIN_LIST,
    SYSTEM_POWER_HINT, SYSTEM_PROCESS_INPUT_MUTE, SYSTEM_PROCESS_IS_AUDIBLE,
    SYSTEM_PROCESS_IS_MASTER, SYSTEM_PROCESS_OBJECT_LIST, SYSTEM_SERVICE_RESTARTED,
    SYSTEM_SLEEPING_IS_ALLOWED, SYSTEM_TAP_LIST, SYSTEM_TRANSLATE_BUNDLE_ID_TO_PLUGIN,
    SYSTEM_TRANSLATE_BUNDLE_ID_TO_TRANSPORT_MANAGER, SYSTEM_TRANSLATE_PID_TO_PROCESS,
    SYSTEM_TRANSLATE_UID_TO_BOX, SYSTEM_TRANSLATE_UID_TO_CLOCK_DEVICE,
    SYSTEM_TRANSLATE_UID_TO_DEVICE, SYSTEM_TRANSLATE_UID_TO_TAP, SYSTEM_TRANSPORT_MANAGER_LIST,
    SYSTEM_UNLOADING_IS_ALLOWED, SYSTEM_USER_ID_CHANGED, SYSTEM_USER_SESSION_IS_ACTIVE_OR_HEADLESS,
};

// Property constants — Process
pub use property::{
    PROCESS_BUNDLE_ID, PROCESS_INPUT_DEVICES, PROCESS_IS_RUNNING, PROCESS_IS_RUNNING_INPUT,
    PROCESS_IS_RUNNING_OUTPUT, PROCESS_OUTPUT_DEVICES, PROCESS_PID,
};

// Property constants — Tap
pub use property::{TAP_FORMAT, TAP_UID};
