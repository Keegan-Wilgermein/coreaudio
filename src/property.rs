//! Property descriptors and constants for CoreAudio HAL objects
//!
//! Each property constant (e.g. [`DEVICE_NAME`]) is a [`Property`] value that
//! encodes the property's value type, target object kind, access mode, and
//! whether it supports listeners — all at the type level
//! Access-mode and listener markers are enforced by the trait bounds on
//! `get_property`, `set_property`, and `add_listener`
//!
//! The marker types ([`ReadOnly`], [`ReadWrite`], [`WriteOnly`],
//! [`Listenable`], [`Silent`], [`NoExtra`], [`NeedElement`], [`NeedQualifier`], [`NeedBoth`]) carry no
//! runtime data; they exist solely to drive compile-time checks

#![allow(unsafe_code)]

// ----- Imports ------------
#[cfg(feature = "process-tap")]
use crate::tap::{TapDescription, encode_tap_description, read_tap_description};
use crate::{
    Scope,
    data_types::*,
    encode::*,
    errors::CoreAudioError,
    io_proc::{RegisteredBufferList, encode_registered_buffer_list, read_registered_buffer_list},
    object::{
        AudioBox, Clock, Control, Device, Global, Plugin, Process, Stream, SubTap, System, Tap,
    },
    read::*,
    run_loop::RunLoop,
    workgroup::OSWorkgroup,
};
#[cfg(feature = "audio-units")]
use crate::{
    audio_unit::{encode::*, read::*, *},
    object::Unit,
};
use core_foundation::{base::TCFType, string::CFString};
#[cfg(feature = "audio-units")]
#[allow(deprecated)]
use objc2_audio_toolbox::{
    kAUAudioMixProperty_EnableSpatialization, kAUAudioMixProperty_SpatialAudioMixMetadata,
    kAUMIDISynthProperty_EnablePreload, kAUNBandEQProperty_BiquadCoefficients,
    kAUNBandEQProperty_MaxNumberOfBands, kAUNBandEQProperty_NumberOfBands,
    kAUNetReceiveProperty_Hostname, kAUNetReceiveProperty_Password, kAUNetSendProperty_Disconnect,
    kAUNetSendProperty_Password, kAUNetSendProperty_PortNum, kAUNetSendProperty_ServiceName,
    kAUNetSendProperty_TransmissionFormat, kAUNetSendProperty_TransmissionFormatIndex,
    kAUSamplerProperty_LoadAudioFiles, kAUSamplerProperty_LoadInstrument,
    kAUSamplerProperty_LoadPresetFromBank, kAUVoiceIOProperty_BypassVoiceProcessing,
    kAUVoiceIOProperty_MuteOutput, kAUVoiceIOProperty_MutedSpeechActivityEventListener,
    kAUVoiceIOProperty_OtherAudioDuckingConfiguration, kAUVoiceIOProperty_VoiceProcessingEnableAGC,
    kAUVoiceIOProperty_VoiceProcessingQuality, kAudioOutputUnitProperty_ChannelMap,
    kAudioOutputUnitProperty_CurrentDevice, kAudioOutputUnitProperty_EnableIO,
    kAudioOutputUnitProperty_HasIO, kAudioOutputUnitProperty_HostReceivesRemoteControlEvents,
    kAudioOutputUnitProperty_HostTransportState, kAudioOutputUnitProperty_IsRunning,
    kAudioOutputUnitProperty_MIDICallbacks, kAudioOutputUnitProperty_NodeComponentDescription,
    kAudioOutputUnitProperty_OSWorkgroup, kAudioOutputUnitProperty_RemoteControlToHost,
    kAudioOutputUnitProperty_SetInputCallback, kAudioOutputUnitProperty_StartTime,
    kAudioOutputUnitProperty_StartTimestampsAtZero, kAudioUnitMigrateProperty_FromPlugin,
    kAudioUnitMigrateProperty_OldAutomation, kAudioUnitOfflineProperty_InputSize,
    kAudioUnitOfflineProperty_OutputSize, kAudioUnitOfflineProperty_PreflightName,
    kAudioUnitOfflineProperty_PreflightRequirements, kAudioUnitOfflineProperty_StartOffset,
    kAudioUnitProperty_3DMixerDistanceAtten, kAudioUnitProperty_AUHostIdentifier,
    kAudioUnitProperty_AddParameterMIDIMapping, kAudioUnitProperty_AllParameterMIDIMappings,
    kAudioUnitProperty_AudioChannelLayout, kAudioUnitProperty_AudioUnitMIDIProtocol,
    kAudioUnitProperty_BypassEffect, kAudioUnitProperty_CPULoad, kAudioUnitProperty_ClassInfo,
    kAudioUnitProperty_ClassInfoFromDocument, kAudioUnitProperty_CocoaUI,
    kAudioUnitProperty_ContextName, kAudioUnitProperty_CurrentPlayTime,
    kAudioUnitProperty_CurrentPreset, kAudioUnitProperty_DeferredRendererExtraLatency,
    kAudioUnitProperty_DeferredRendererPullSize, kAudioUnitProperty_DeferredRendererWaitFrames,
    kAudioUnitProperty_DependentParameters, kAudioUnitProperty_DistanceAttenuationData,
    kAudioUnitProperty_DopplerShift, kAudioUnitProperty_ElementCount,
    kAudioUnitProperty_ElementName, kAudioUnitProperty_FactoryPresets,
    kAudioUnitProperty_FastDispatch, kAudioUnitProperty_FrequencyResponse,
    kAudioUnitProperty_GetUIComponentList, kAudioUnitProperty_HostCallbacks,
    kAudioUnitProperty_HostMIDIProtocol, kAudioUnitProperty_HotMapParameterMIDIMapping,
    kAudioUnitProperty_IconLocation, kAudioUnitProperty_InPlaceProcessing,
    kAudioUnitProperty_InputAnchorTimeStamp, kAudioUnitProperty_InputSamplesInOutput,
    kAudioUnitProperty_IsInterAppConnected, kAudioUnitProperty_LastRenderError,
    kAudioUnitProperty_LastRenderSampleTime, kAudioUnitProperty_Latency,
    kAudioUnitProperty_LoadedOutOfProcess, kAudioUnitProperty_MIDIControlMapping,
    kAudioUnitProperty_MIDIOutputBufferSizeHint, kAudioUnitProperty_MIDIOutputCallback,
    kAudioUnitProperty_MIDIOutputCallbackInfo, kAudioUnitProperty_MIDIOutputEventListCallback,
    kAudioUnitProperty_MakeConnection, kAudioUnitProperty_MatrixDimensions,
    kAudioUnitProperty_MatrixLevels, kAudioUnitProperty_MaximumFramesPerSlice,
    kAudioUnitProperty_MeterClipping, kAudioUnitProperty_MeteringMode, kAudioUnitProperty_NickName,
    kAudioUnitProperty_OfflineRender, kAudioUnitProperty_PannerMode,
    kAudioUnitProperty_ParameterClumpName, kAudioUnitProperty_ParameterHistoryInfo,
    kAudioUnitProperty_ParameterIDName, kAudioUnitProperty_ParameterInfo,
    kAudioUnitProperty_ParameterList, kAudioUnitProperty_ParameterStringFromValue,
    kAudioUnitProperty_ParameterValueFromString, kAudioUnitProperty_ParameterValueStrings,
    kAudioUnitProperty_ParametersForOverview, kAudioUnitProperty_PeerURL,
    kAudioUnitProperty_PresentPreset, kAudioUnitProperty_PresentationLatency,
    kAudioUnitProperty_RemoteControlEventListener, kAudioUnitProperty_RemoveParameterMIDIMapping,
    kAudioUnitProperty_RenderContextObserver, kAudioUnitProperty_RenderQuality,
    kAudioUnitProperty_RequestViewController, kAudioUnitProperty_ReverbPreset,
    kAudioUnitProperty_ReverbRoomType, kAudioUnitProperty_SRCAlgorithm,
    kAudioUnitProperty_SampleRate, kAudioUnitProperty_SampleRateConverterComplexity,
    kAudioUnitProperty_ScheduleAudioSlice, kAudioUnitProperty_ScheduleStartTimeStamp,
    kAudioUnitProperty_ScheduledFileBufferSizeFrames, kAudioUnitProperty_ScheduledFileIDs,
    kAudioUnitProperty_ScheduledFileNumberBuffers, kAudioUnitProperty_ScheduledFilePrime,
    kAudioUnitProperty_ScheduledFileRegion, kAudioUnitProperty_SetExternalBuffer,
    kAudioUnitProperty_SetRenderCallback, kAudioUnitProperty_ShouldAllocateBuffer,
    kAudioUnitProperty_SpatialMixerAnyInputIsUsingPersonalizedHRTF,
    kAudioUnitProperty_SpatialMixerAttenuationCurve, kAudioUnitProperty_SpatialMixerDistanceParams,
    kAudioUnitProperty_SpatialMixerEnableHeadTracking, kAudioUnitProperty_SpatialMixerOutputType,
    kAudioUnitProperty_SpatialMixerPersonalizedHRTFMode,
    kAudioUnitProperty_SpatialMixerPointSourceInHeadMode,
    kAudioUnitProperty_SpatialMixerRenderingFlags, kAudioUnitProperty_SpatialMixerSourceMode,
    kAudioUnitProperty_SpatializationAlgorithm, kAudioUnitProperty_SpeakerConfiguration,
    kAudioUnitProperty_StreamFormat, kAudioUnitProperty_SupportedChannelLayoutTags,
    kAudioUnitProperty_SupportedNumChannels, kAudioUnitProperty_SupportsMPE,
    kAudioUnitProperty_TailTime, kAudioUnitProperty_UsesInternalReverb, kAudioUnitScope_Global,
    kAudioUnitScope_Group, kAudioUnitScope_Input, kAudioUnitScope_Output, kAudioUnitScope_Part,
    kMusicDeviceProperty_BankName, kMusicDeviceProperty_DualSchedulingMode,
    kMusicDeviceProperty_GroupOutputBus, kMusicDeviceProperty_InstrumentCount,
    kMusicDeviceProperty_InstrumentName, kMusicDeviceProperty_InstrumentNumber,
    kMusicDeviceProperty_MIDIXMLNames, kMusicDeviceProperty_PartGroup,
    kMusicDeviceProperty_SoundBankData, kMusicDeviceProperty_SoundBankFSRef,
    kMusicDeviceProperty_SoundBankFSSpec, kMusicDeviceProperty_SoundBankURL,
    kMusicDeviceProperty_StreamFromDisk, kMusicDeviceProperty_SupportsStartStopNote,
};
use objc2_audio_toolbox::{
    kAudioHardwareServiceDeviceProperty_VirtualMainBalance,
    kAudioHardwareServiceDeviceProperty_VirtualMainVolume,
};
#[allow(deprecated)]
use objc2_core_audio::kAudioHardwarePropertyProcessIsMaster;
#[cfg(feature = "process-tap")]
use objc2_core_audio::kAudioTapPropertyDescription;
use objc2_core_audio::{
    AudioObjectPropertyAddress, AudioObjectPropertyScope, AudioObjectPropertySelector,
    kAudioAggregateDevicePropertyActiveSubDeviceList, kAudioAggregateDevicePropertyClockDevice,
    kAudioAggregateDevicePropertyComposition, kAudioAggregateDevicePropertyFullSubDeviceList,
    kAudioAggregateDevicePropertyMainSubDevice, kAudioAggregateDevicePropertySubTapList,
    kAudioAggregateDevicePropertyTapList, kAudioBooleanControlPropertyValue,
    kAudioBoxPropertyAcquired, kAudioBoxPropertyAcquisitionFailed, kAudioBoxPropertyBoxUID,
    kAudioBoxPropertyClockDeviceList, kAudioBoxPropertyDeviceList, kAudioBoxPropertyHasAudio,
    kAudioBoxPropertyHasMIDI, kAudioBoxPropertyHasVideo, kAudioBoxPropertyIsProtected,
    kAudioBoxPropertyTransportType, kAudioClockDevicePropertyAvailableNominalSampleRates,
    kAudioClockDevicePropertyClockDomain, kAudioClockDevicePropertyControlList,
    kAudioClockDevicePropertyDeviceIsAlive, kAudioClockDevicePropertyDeviceIsRunning,
    kAudioClockDevicePropertyDeviceUID, kAudioClockDevicePropertyLatency,
    kAudioClockDevicePropertyNominalSampleRate, kAudioClockDevicePropertyTransportType,
    kAudioControlPropertyElement, kAudioControlPropertyScope, kAudioControlPropertyVariant,
    kAudioDeviceProcessorOverload, kAudioDevicePropertyActualSampleRate,
    kAudioDevicePropertyAvailableNominalSampleRates, kAudioDevicePropertyBufferFrameSize,
    kAudioDevicePropertyBufferFrameSizeRange, kAudioDevicePropertyBufferSize,
    kAudioDevicePropertyBufferSizeRange, kAudioDevicePropertyChannelCategoryName,
    kAudioDevicePropertyChannelName, kAudioDevicePropertyChannelNominalLineLevel,
    kAudioDevicePropertyChannelNominalLineLevelNameForID,
    kAudioDevicePropertyChannelNominalLineLevelNameForIDCFString,
    kAudioDevicePropertyChannelNominalLineLevels, kAudioDevicePropertyChannelNumberName,
    kAudioDevicePropertyClipLight, kAudioDevicePropertyClockAlgorithm,
    kAudioDevicePropertyClockDevice, kAudioDevicePropertyClockDomain,
    kAudioDevicePropertyClockIsStable, kAudioDevicePropertyClockSource,
    kAudioDevicePropertyClockSourceKindForID, kAudioDevicePropertyClockSourceNameForID,
    kAudioDevicePropertyClockSourceNameForIDCFString, kAudioDevicePropertyClockSources,
    kAudioDevicePropertyConfigurationApplication, kAudioDevicePropertyDataSource,
    kAudioDevicePropertyDataSourceKindForID, kAudioDevicePropertyDataSourceNameForID,
    kAudioDevicePropertyDataSourceNameForIDCFString, kAudioDevicePropertyDataSources,
    kAudioDevicePropertyDeviceCanBeDefaultDevice,
    kAudioDevicePropertyDeviceCanBeDefaultSystemDevice, kAudioDevicePropertyDeviceHasChanged,
    kAudioDevicePropertyDeviceIsAlive, kAudioDevicePropertyDeviceIsRunning,
    kAudioDevicePropertyDeviceIsRunningSomewhere, kAudioDevicePropertyDeviceManufacturer,
    kAudioDevicePropertyDeviceName, kAudioDevicePropertyDeviceUID,
    kAudioDevicePropertyDriverShouldOwniSub, kAudioDevicePropertyHighPassFilterSetting,
    kAudioDevicePropertyHighPassFilterSettingNameForID,
    kAudioDevicePropertyHighPassFilterSettingNameForIDCFString,
    kAudioDevicePropertyHighPassFilterSettings, kAudioDevicePropertyHogMode,
    kAudioDevicePropertyIOCycleUsage, kAudioDevicePropertyIOProcStreamUsage,
    kAudioDevicePropertyIOStoppedAbnormally, kAudioDevicePropertyIOThreadOSWorkgroup,
    kAudioDevicePropertyIcon, kAudioDevicePropertyIsHidden, kAudioDevicePropertyJackIsConnected,
    kAudioDevicePropertyLatency, kAudioDevicePropertyListenback, kAudioDevicePropertyModelUID,
    kAudioDevicePropertyMute, kAudioDevicePropertyNominalSampleRate,
    kAudioDevicePropertyPhantomPower, kAudioDevicePropertyPhaseInvert,
    kAudioDevicePropertyPlayThru, kAudioDevicePropertyPlayThruDestination,
    kAudioDevicePropertyPlayThruDestinationNameForID,
    kAudioDevicePropertyPlayThruDestinationNameForIDCFString,
    kAudioDevicePropertyPlayThruDestinations, kAudioDevicePropertyPlayThruSolo,
    kAudioDevicePropertyPlayThruStereoPan, kAudioDevicePropertyPlayThruStereoPanChannels,
    kAudioDevicePropertyPlayThruVolumeDecibels, kAudioDevicePropertyPlayThruVolumeDecibelsToScalar,
    kAudioDevicePropertyPlayThruVolumeDecibelsToScalarTransferFunction,
    kAudioDevicePropertyPlayThruVolumeRangeDecibels, kAudioDevicePropertyPlayThruVolumeScalar,
    kAudioDevicePropertyPlayThruVolumeScalarToDecibels, kAudioDevicePropertyPlugIn,
    kAudioDevicePropertyPreferredChannelLayout, kAudioDevicePropertyPreferredChannelsForStereo,
    kAudioDevicePropertyProcessMute, kAudioDevicePropertyRegisterBufferList,
    kAudioDevicePropertyRelatedDevices, kAudioDevicePropertySafetyOffset, kAudioDevicePropertySolo,
    kAudioDevicePropertyStereoPan, kAudioDevicePropertyStereoPanChannels,
    kAudioDevicePropertyStreamConfiguration, kAudioDevicePropertyStreamFormat,
    kAudioDevicePropertyStreamFormatMatch, kAudioDevicePropertyStreamFormatSupported,
    kAudioDevicePropertyStreamFormats, kAudioDevicePropertyStreams, kAudioDevicePropertySubMute,
    kAudioDevicePropertySubVolumeDecibels, kAudioDevicePropertySubVolumeDecibelsToScalar,
    kAudioDevicePropertySubVolumeDecibelsToScalarTransferFunction,
    kAudioDevicePropertySubVolumeRangeDecibels, kAudioDevicePropertySubVolumeScalar,
    kAudioDevicePropertySubVolumeScalarToDecibels, kAudioDevicePropertySupportsMixing,
    kAudioDevicePropertyTalkback, kAudioDevicePropertyTransportType,
    kAudioDevicePropertyUsesVariableBufferFrameSizes,
    kAudioDevicePropertyVoiceActivityDetectionEnable,
    kAudioDevicePropertyVoiceActivityDetectionState, kAudioDevicePropertyVolumeDecibels,
    kAudioDevicePropertyVolumeDecibelsToScalar,
    kAudioDevicePropertyVolumeDecibelsToScalarTransferFunction,
    kAudioDevicePropertyVolumeRangeDecibels, kAudioDevicePropertyVolumeScalar,
    kAudioDevicePropertyVolumeScalarToDecibels, kAudioDevicePropertyWantsControlsRestored,
    kAudioDevicePropertyWantsStreamFormatsRestored, kAudioDevicePropertyZeroTimeStampPeriod,
    kAudioEndPointDevicePropertyComposition, kAudioEndPointDevicePropertyEndPointList,
    kAudioEndPointDevicePropertyIsPrivate, kAudioHardwarePropertyBootChimeVolumeDecibels,
    kAudioHardwarePropertyBootChimeVolumeDecibelsToScalar,
    kAudioHardwarePropertyBootChimeVolumeDecibelsToScalarTransferFunction,
    kAudioHardwarePropertyBootChimeVolumeRangeDecibels,
    kAudioHardwarePropertyBootChimeVolumeScalar,
    kAudioHardwarePropertyBootChimeVolumeScalarToDecibels, kAudioHardwarePropertyBoxList,
    kAudioHardwarePropertyClockDeviceList, kAudioHardwarePropertyDefaultInputDevice,
    kAudioHardwarePropertyDefaultOutputDevice, kAudioHardwarePropertyDefaultSystemOutputDevice,
    kAudioHardwarePropertyDeviceForUID, kAudioHardwarePropertyDevices,
    kAudioHardwarePropertyHogModeIsAllowed, kAudioHardwarePropertyIsInitingOrExiting,
    kAudioHardwarePropertyMixStereoToMono, kAudioHardwarePropertyPlugInForBundleID,
    kAudioHardwarePropertyPlugInList, kAudioHardwarePropertyPowerHint,
    kAudioHardwarePropertyProcessInputMute, kAudioHardwarePropertyProcessIsAudible,
    kAudioHardwarePropertyProcessIsMain, kAudioHardwarePropertyProcessObjectList,
    kAudioHardwarePropertyRunLoop, kAudioHardwarePropertyServiceRestarted,
    kAudioHardwarePropertySleepingIsAllowed, kAudioHardwarePropertyTapList,
    kAudioHardwarePropertyTranslateBundleIDToPlugIn,
    kAudioHardwarePropertyTranslateBundleIDToTransportManager,
    kAudioHardwarePropertyTranslatePIDToProcessObject, kAudioHardwarePropertyTranslateUIDToBox,
    kAudioHardwarePropertyTranslateUIDToClockDevice, kAudioHardwarePropertyTranslateUIDToDevice,
    kAudioHardwarePropertyTranslateUIDToTap, kAudioHardwarePropertyTransportManagerList,
    kAudioHardwarePropertyUnloadingIsAllowed, kAudioHardwarePropertyUserIDChanged,
    kAudioHardwarePropertyUserSessionIsActiveOrHeadless,
    kAudioLevelControlPropertyConvertDecibelsToScalar,
    kAudioLevelControlPropertyConvertScalarToDecibels, kAudioLevelControlPropertyDecibelRange,
    kAudioLevelControlPropertyDecibelValue,
    kAudioLevelControlPropertyDecibelsToScalarTransferFunction,
    kAudioLevelControlPropertyScalarValue, kAudioObjectPropertyBaseClass,
    kAudioObjectPropertyClass, kAudioObjectPropertyControlList, kAudioObjectPropertyCreator,
    kAudioObjectPropertyCustomPropertyInfoList, kAudioObjectPropertyElementCategoryName,
    kAudioObjectPropertyElementMain, kAudioObjectPropertyElementName,
    kAudioObjectPropertyElementNumberName, kAudioObjectPropertyFirmwareVersion,
    kAudioObjectPropertyIdentify, kAudioObjectPropertyListenerAdded,
    kAudioObjectPropertyListenerRemoved, kAudioObjectPropertyManufacturer,
    kAudioObjectPropertyModelName, kAudioObjectPropertyName, kAudioObjectPropertyOwnedObjects,
    kAudioObjectPropertyOwner, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyScopeInput,
    kAudioObjectPropertyScopeOutput, kAudioObjectPropertyScopePlayThrough,
    kAudioObjectPropertySerialNumber, kAudioPlugInCreateAggregateDevice,
    kAudioPlugInDestroyAggregateDevice, kAudioPlugInPropertyBoxList, kAudioPlugInPropertyBundleID,
    kAudioPlugInPropertyClockDeviceList, kAudioPlugInPropertyDeviceList,
    kAudioPlugInPropertyResourceBundle, kAudioPlugInPropertyTranslateUIDToBox,
    kAudioPlugInPropertyTranslateUIDToClockDevice, kAudioPlugInPropertyTranslateUIDToDevice,
    kAudioProcessPropertyBundleID, kAudioProcessPropertyDevices, kAudioProcessPropertyIsRunning,
    kAudioProcessPropertyIsRunningInput, kAudioProcessPropertyIsRunningOutput,
    kAudioProcessPropertyPID, kAudioSelectorControlPropertyAvailableItems,
    kAudioSelectorControlPropertyCurrentItem, kAudioSelectorControlPropertyItemKind,
    kAudioSelectorControlPropertyItemName, kAudioSliderControlPropertyRange,
    kAudioSliderControlPropertyValue, kAudioStereoPanControlPropertyPanningChannels,
    kAudioStereoPanControlPropertyValue, kAudioStreamPropertyAvailablePhysicalFormats,
    kAudioStreamPropertyAvailableVirtualFormats, kAudioStreamPropertyDirection,
    kAudioStreamPropertyIsActive, kAudioStreamPropertyLatency, kAudioStreamPropertyPhysicalFormat,
    kAudioStreamPropertyPhysicalFormatMatch, kAudioStreamPropertyPhysicalFormatSupported,
    kAudioStreamPropertyPhysicalFormats, kAudioStreamPropertyStartingChannel,
    kAudioStreamPropertyTerminalType, kAudioStreamPropertyVirtualFormat,
    kAudioSubDevicePropertyDriftCompensation, kAudioSubDevicePropertyDriftCompensationQuality,
    kAudioSubDevicePropertyExtraLatency, kAudioSubTapPropertyDriftCompensation,
    kAudioSubTapPropertyDriftCompensationQuality, kAudioSubTapPropertyExtraLatency,
    kAudioTapPropertyFormat, kAudioTapPropertyUID, kAudioTransportManagerCreateEndPointDevice,
    kAudioTransportManagerDestroyEndPointDevice, kAudioTransportManagerPropertyEndPointList,
    kAudioTransportManagerPropertyTranslateUIDToEndPoint,
    kAudioTransportManagerPropertyTransportType,
};
use objc2_core_audio_types::{AudioStreamBasicDescription, AudioValueRange};
use std::{marker::PhantomData, path::PathBuf, sync::Arc};

// ---- Structs -------------
/// Indicates a property to be read only
pub struct ReadOnly;

/// Indicates a property to be readable and writeable
pub struct ReadWrite;

/// Indicates a property to be write only
///
/// Reading one is a compile error:
///
#[cfg_attr(feature = "audio-units", doc = "```compile_fail,E0277")]
#[cfg_attr(not(feature = "audio-units"), doc = "```ignore")]
/// use coreaudio::{AudioUnit, MissingElement, UNIT_INPUT_SET_RENDER_CALLBACK};
///
/// fn read(unit: &AudioUnit) {
///     let _ = unit.get_property(UNIT_INPUT_SET_RENDER_CALLBACK.for_element(0));
/// }
/// ```
pub struct WriteOnly;

/// Indicates a property to be listenable
pub struct Listenable;

/// Indicates a property to be unlistenable
pub struct Silent;

/// Indicates a property needs no extra data
pub struct NoExtra;

/// Indicates a property still needs an element
pub struct NeedElement;

/// Indicates a property still needs qualifier data
pub struct NeedQualifier<T>(T);

/// Indicates a property still needs both an element and qualifier data
pub struct NeedBoth<T>(T);

/// A typed descriptor for a single CoreAudio property
///
/// The type parameters encode everything the compiler needs to enforce correct
/// usage:
/// - `T` — the Rust type the property value deserialises to
/// - `Object` — which [`AudioObject`](crate::AudioObject) kind owns this property
/// - `Access` — [`ReadOnly`], [`ReadWrite`] or [`WriteOnly`]; gates
///   `get_property` and `set_property`
/// - `L` — [`Listenable`] or [`Silent`]; gates `add_listener`
/// - `E` — readiness marker: [`NoExtra`] means the property is fully
///   specified; [`NeedElement`], [`NeedQualifier`], and [`NeedBoth`] indicate
///   that `.for_element()` or `.with_qualifier()` must be called first
#[derive(Clone)]
pub struct Property<T, Object, Access, L, E> {
    /// CoreAudio address (selector, scope, element)
    pub(crate) address: AudioObjectPropertyAddress,
    /// Whether the size of the property data is known or must be queried
    pub(crate) size: PropertySize,
    /// Deserialises the raw byte buffer returned by CoreAudio into `T`
    pub(crate) read: fn(&[u8]) -> Result<T, CoreAudioError>,
    /// Serialises a value of type `T` into bytes for `AudioObjectSetPropertyData`
    /// The result also owns anything those bytes point to (a string's
    /// `CFString`), so it must outlive the call
    ///
    /// Every property has one, including [`ReadOnly`] ones: the access marker
    /// gates `set_property`, but `force_set_property` can still write them
    pub(crate) encode: fn(T) -> Qualifier,
    /// Optional qualifier passed alongside the property address
    pub(crate) qualifier: Option<Qualifier>,
    _object: PhantomData<Object>,
    _access: PhantomData<Access>,
    _listenable: PhantomData<L>,
    _extra_data: PhantomData<E>,
}

impl<T, Object, Access, L, E> Property<T, Object, Access, L, E> {
    /// Constructs a `Property` from its address, size, read function, and
    /// encode function
    /// The qualifier starts as `None`
    pub(crate) const fn new(
        address: AudioObjectPropertyAddress,
        size: PropertySize,
        read: fn(&[u8]) -> Result<T, CoreAudioError>,
        encode: fn(T) -> Qualifier,
    ) -> Self {
        Self {
            address,
            size,
            read,
            encode,
            qualifier: None,
            _object: PhantomData,
            _access: PhantomData,
            _listenable: PhantomData,
            _extra_data: PhantomData,
        }
    }
}

/// Qualifier data as CoreAudio takes it: the bytes, plus anything they point
/// to, kept alive for as long as the property that carries them
#[derive(Clone)]
pub struct Qualifier {
    pub(crate) bytes: Vec<u8>,
    /// What `bytes` points to, if anything
    /// A CoreFoundation qualifier (a `CFStringRef`, `CFArrayRef`, ...) is a
    /// pointer: `bytes` holds the pointer, and this holds the object it points to
    ///
    /// Only read by units: everything else just needs it to stay alive
    #[cfg_attr(not(feature = "audio-units"), allow(dead_code))]
    pub(crate) owner: Option<Arc<dyn KeepAlive>>,
}

/// Something the bytes of a [`Qualifier`] point to
///
/// `AudioObject` only needs it to live as long as the call
/// An [`AudioUnit`](crate::AudioUnit) holds on to it until
/// [`finished`](Self::finished), because units go on using callbacks and
/// buffers after the call that set them has returned
pub(crate) trait KeepAlive: Send + Sync {
    /// Tells the value which unit it's about to be given to
    ///
    /// Returning an error refuses the unit, before it sees the value
    #[cfg(feature = "audio-units")]
    fn attach(&self, _unit: &AudioUnit) -> Result<(), CoreAudioError> {
        Ok(())
    }

    #[cfg(feature = "audio-units")]
    /// Whether CoreAudio is done with the value once the call setting it has
    /// returned
    fn finished(&self) -> bool {
        true
    }

    /// Whether the value feeds input `bus` of the unit it was given to
    #[cfg(feature = "audio-units")]
    fn feeds(&self, _bus: u32) -> bool {
        false
    }

    /// Tells a value that feeds an input that something else feeds it now
    ///
    /// `idle` says whether the unit can't be rendering at the moment
    #[cfg(feature = "audio-units")]
    fn replaced(&self, _idle: bool) {}
}

/// A value that's only held to be dropped later
struct Held<T> {
    _value: T,
    #[cfg(feature = "audio-units")]
    /// Whether it has to live as long as the unit it's given to
    for_life: bool,
}

// The value can't be reached from here, only dropped
// What's held are CoreFoundation objects, whose reference counts are atomic,
// plain buffers, and blocks made from closures that are `Send + Sync`
unsafe impl<T> Send for Held<T> {}
unsafe impl<T> Sync for Held<T> {}

impl<T> KeepAlive for Held<T> {
    #[cfg(feature = "audio-units")]
    fn finished(&self) -> bool {
        !self.for_life
    }
}

impl Qualifier {
    /// Qualifier data that's just these bytes
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes, owner: None }
    }

    /// Data that points into `value`, which CoreAudio copies or retains during
    /// the call
    pub(crate) fn holding<T: 'static>(bytes: Vec<u8>, value: T) -> Self {
        Self::owned_by(
            bytes,
            Arc::new(Held {
                _value: value,
                #[cfg(feature = "audio-units")]
                for_life: false,
            }),
        )
    }

    #[cfg(feature = "audio-units")]
    /// Data that points into `value`, which a unit may use until it's disposed
    /// of
    pub(crate) fn holding_for_life<T: 'static>(bytes: Vec<u8>, value: T) -> Self {
        Self::owned_by(
            bytes,
            Arc::new(Held {
                _value: value,
                for_life: true,
            }),
        )
    }

    /// Data that points into `owner`
    pub(crate) fn owned_by(bytes: Vec<u8>, owner: Arc<dyn KeepAlive>) -> Self {
        Self {
            bytes,
            owner: Some(owner),
        }
    }

    /// A string qualifier: CoreAudio takes a `CFStringRef`, not the text
    pub(crate) fn from_string(value: &str) -> Self {
        Self::from_object(CFString::new(value))
    }

    /// A CoreFoundation qualifier: CoreAudio takes a reference to the object
    pub(crate) fn from_object<T: TCFType>(object: T) -> Self {
        let pointer = object.as_CFTypeRef() as usize;
        Self::holding(pointer.to_ne_bytes().to_vec(), object.into_CFType())
    }
}

// ---- Helpers ----

/// Constructs an `AudioObjectPropertyAddress` with `mElement` set to
/// `kAudioObjectPropertyElementMain`
const fn address(
    selector: AudioObjectPropertySelector,
    scope: AudioObjectPropertyScope,
) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        mSelector: selector,
        mScope: scope,
        mElement: kAudioObjectPropertyElementMain,
    }
}

// ---- Selectors ----

/// Missing from `objc2-core-audio`
#[allow(non_upper_case_globals)]
const kAudioDevicePropertySuggestedReferenceDevice: AudioObjectPropertySelector =
    u32::from_be_bytes(*b"eord");

// ---- AudioObject constants ----
// These properties are defined on the base AudioObject type and apply to any audio object

/// The class ID of the superclass of this object's class
///
/// Used to walk the CoreAudio class hierarchy
/// For example, an `AudioDevice`'s base class is `AudioObject`
pub const OBJECT_BASE_CLASS: Property<u32, Global, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioObjectPropertyBaseClass,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The class ID identifying what kind of object this is
///
/// For example, `kAudioDeviceClassID` for a device or `kAudioStreamClassID`
/// for a stream
/// Use this alongside `OBJECT_BASE_CLASS` to inspect the full type hierarchy of
/// an object
pub const OBJECT_CLASS: Property<u32, Global, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioObjectPropertyClass, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The `AudioObjectID` of the object that owns this one
///
/// For a stream, this is the device it belongs to
/// For a device, this is the system object
/// Useful for traversing the object tree upward
pub const OBJECT_OWNER: Property<AudioObjectID, Global, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioObjectPropertyOwner, kAudioObjectPropertyScopeGlobal),
        PropertySize::Known(size_of::<AudioObjectID>() as u32),
        read_audio_object_id,
        encode_audio_object_id,
    );

/// The model name of the hardware this object represents, as provided by the manufacturer
///
/// Unlike the display name, this reflects the hardware model rather than any
/// user-assigned label — e.g. "Scarlett 2i2" rather than "My Interface"
pub const OBJECT_MODEL_NAME: Property<String, Global, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioObjectPropertyModelName,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The name of the company that manufactured the hardware this object represents
pub const OBJECT_MANUFACTURER: Property<String, Global, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioObjectPropertyManufacturer,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The display name of the specified element (channel) within the specified scope
///
/// Elements correspond to individual channels — for example, "Front Left" or
/// "Rear Right"
/// Element 0 (`kAudioObjectPropertyElementMain`) names the object as a whole
/// rather than a specific channel
pub const OBJECT_ELEMENT_NAME: Property<String, Global, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioObjectPropertyElementName,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The category name of the specified element, describing the type of signal it carries
///
/// Describes what role the channel plays — for example, "Headphones",
/// "Microphone", or "Line In" — rather than just its position
pub const OBJECT_ELEMENT_CATEGORY_NAME: Property<String, Global, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioObjectPropertyElementCategoryName,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The ordinal name of the specified element — typically its channel number as a string
///
/// Where `OBJECT_ELEMENT_NAME` gives a descriptive label like "Front Left",
/// this gives a positional label like "1" or "2"
pub const OBJECT_ELEMENT_NUMBER_NAME: Property<String, Global, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioObjectPropertyElementNumberName,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The display name of the specified input channel on a device
///
/// Devices usually name their channels per scope, so the global
/// `OBJECT_ELEMENT_NAME` often reads empty where this returns a name — e.g.
/// "Channel 1" on an iPhone, or "Mic/Line 1" on an audio interface
/// Element 0 names the device's input side as a whole
pub const DEVICE_INPUT_ELEMENT_NAME: Property<String, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioObjectPropertyElementName,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The display name of the specified output channel on a device
///
/// The output-side counterpart of `DEVICE_INPUT_ELEMENT_NAME`
pub const DEVICE_OUTPUT_ELEMENT_NAME: Property<String, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioObjectPropertyElementName,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The category name of the specified element, describing the type of signal it carries
///
/// Describes what role the channel plays — for example, "Headphones",
/// "Microphone", or "Line In" — rather than just its position
///
/// Input scoped
pub const DEVICE_INPUT_ELEMENT_CATEGORY_NAME: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioObjectPropertyElementCategoryName,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The category name of the specified element, describing the type of signal it carries
///
/// Describes what role the channel plays — for example, "Headphones",
/// "Microphone", or "Line In" — rather than just its position
///
/// Output scoped
pub const DEVICE_OUTPUT_ELEMENT_CATEGORY_NAME: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioObjectPropertyElementCategoryName,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The ordinal name of the specified element — typically its channel number as a string
///
/// Where `OBJECT_ELEMENT_NAME` gives a descriptive label like "Front Left",
/// this gives a positional label like "1" or "2"
///
/// Input scoped
pub const DEVICE_INPUT_ELEMENT_NUMBER_NAME: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioObjectPropertyElementNumberName,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The ordinal name of the specified element — typically its channel number as a string
///
/// Where `OBJECT_ELEMENT_NAME` gives a descriptive label like "Front Left",
/// this gives a positional label like "1" or "2"
///
/// Output scoped
pub const DEVICE_OUTPUT_ELEMENT_NUMBER_NAME: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioObjectPropertyElementNumberName,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The `AudioObjectID`s of all objects directly owned by this object, filtered by class
///
/// The qualifier is a list of `AudioClassID` values (`u32`)
/// Only objects whose class matches one of the provided IDs are returned
/// Pass an empty list to return all owned objects regardless of class
pub const OBJECT_OWNED_OBJECTS: Property<
    Vec<AudioObjectID>,
    Global,
    ReadOnly,
    Listenable,
    NeedQualifier<Vec<u32>>,
> = Property::new(
    address(
        kAudioObjectPropertyOwnedObjects,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The bundle ID of the HAL plug-in that created this object
///
/// For Apple built-in hardware this is the Apple HAL plug-in; for third-party
/// devices it identifies the driver
/// Useful for associating an object with its vendor's software
pub const OBJECT_CREATOR: Property<String, Global, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioObjectPropertyCreator, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The display name of the object
///
/// Devices, streams and the system object have their own `DEVICE_NAME`,
/// `STREAM_NAME` and `SYSTEM_NAME`
/// Not every object has a name; process objects, for example, don't
pub const OBJECT_NAME: Property<String, Global, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioObjectPropertyName, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// Whether the hardware is currently identifying itself to the user
///
/// Write `true` to make the hardware show which unit it is, typically by
/// flashing a light, and `false` to stop
/// Not all hardware supports this
pub const OBJECT_IDENTIFY: Property<bool, Global, ReadWrite, Listenable, NoExtra> = Property::new(
    address(
        kAudioObjectPropertyIdentify,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The serial number of the hardware this object represents
///
/// Not all hardware reports one
pub const OBJECT_SERIAL_NUMBER: Property<String, Global, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioObjectPropertySerialNumber,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The firmware version of the hardware this object represents
///
/// Not all hardware reports one
pub const OBJECT_FIRMWARE_VERSION: Property<String, Global, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioObjectPropertyFirmwareVersion,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The custom properties the object's HAL plug-in has added to it
///
/// Each entry gives the property's selector and the kind of data its value
/// and qualifier carry
pub const OBJECT_CUSTOM_PROPERTY_INFO_LIST: Property<
    Vec<CustomPropertyInfo>,
    Global,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioObjectPropertyCustomPropertyInfoList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_custom_property_info,
    encode_vec_custom_property_info,
);

/// The address a listener was just added to
///
/// The HAL uses this to notify plug-in objects; CoreAudio says it is not for
/// applications
pub const OBJECT_LISTENER_ADDED: Property<PropertyAddress, Global, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioObjectPropertyListenerAdded,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_property_address,
        encode_property_address,
    );

/// The address a listener was just removed from
///
/// The HAL uses this to notify plug-in objects; CoreAudio says it is not for
/// applications
pub const OBJECT_LISTENER_REMOVED: Property<PropertyAddress, Global, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioObjectPropertyListenerRemoved,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_property_address,
        encode_property_address,
    );

// ---- Device constants ----

/// The display name of the device, as shown in Audio MIDI Setup and system UIs
///
/// This can change if the user renames the device
/// Listen to be notified of name changes
pub const DEVICE_NAME: Property<String, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioObjectPropertyName, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// A persistent string that uniquely identifies this specific hardware unit
///
/// Unlike the numeric `AudioObjectID` which changes across boots and
/// reconnects, this UID is stable and suitable for storing in preferences to
/// refer to a specific device later
/// It is unique per physical unit, unlike `DEVICE_MODEL_UID` which is the same
/// for all devices of the same model
pub const DEVICE_UID: Property<String, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyDeviceUID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// Whether the device is still physically present and operational
///
/// Becomes `false` when a USB or Bluetooth device is disconnected
/// Listen to this property to detect device removal without polling
pub const DEVICE_IS_ALIVE: Property<bool, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyDeviceIsAlive,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the device currently has any active I/O clients
///
/// `true` while any process holds an `IOProc` or is otherwise driving I/O on
/// the device
/// A device may still be alive but not running if no client has started audio
pub const DEVICE_IS_RUNNING: Property<bool, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyDeviceIsRunning,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether any process, not just this one, is doing I/O on the device
///
/// Listen to find out when another app starts or stops using the device
pub const DEVICE_IS_RUNNING_SOMEWHERE: Property<bool, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyDeviceIsRunningSomewhere,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The sample rate the device is currently running at, in Hz
///
/// Writing this requests a sample rate change; the actual change may happen
/// asynchronously
/// Listen to confirm when the new rate takes effect
/// The requested rate must appear in `DEVICE_AVAILABLE_SAMPLE_RATES`
pub const DEVICE_NOMINAL_SAMPLE_RATE: Property<f64, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyNominalSampleRate,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

/// The sample rate the device is actually running at, in Hz, as measured from
/// its time stamps
///
/// This drifts slightly around `DEVICE_NOMINAL_SAMPLE_RATE` as the hardware
/// clock wanders
pub const DEVICE_ACTUAL_SAMPLE_RATE: Property<f64, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyActualSampleRate,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

/// The set of sample rates — or continuous ranges — that the device hardware supports
///
/// Some devices expose discrete values; others expose a range with a min and
/// max
/// Use this to populate a sample rate selector and to validate a rate before
/// writing `DEVICE_NOMINAL_SAMPLE_RATE`
pub const DEVICE_AVAILABLE_SAMPLE_RATES: Property<
    Vec<SampleRateRange>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyAvailableNominalSampleRates,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_sample_rate_range,
    encode_vec_sample_rate_range,
);

/// The number of frames in each I/O cycle
///
/// Smaller values reduce latency but increase CPU overhead
/// Must fall within the bounds reported by `DEVICE_BUFFER_FRAME_SIZE_RANGE`
/// If `DEVICE_USES_VARIABLE_BUFFER_FRAME_SIZES` is set, the device ignores this
/// and delivers variable-length cycles instead
pub const DEVICE_BUFFER_FRAME_SIZE: Property<u32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyBufferFrameSize,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The minimum and maximum buffer frame sizes this device supports
///
/// Use this to clamp or validate a requested buffer size before writing
/// `DEVICE_BUFFER_FRAME_SIZE`
pub const DEVICE_BUFFER_FRAME_SIZE_RANGE: Property<
    BufferFrameSizeRange,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyBufferFrameSizeRange,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_buffer_size_range,
    encode_buffer_size_range,
);

/// Frames of latency added by the device hardware on the input path
///
/// Does not include the I/O buffer size
/// Add this to `STREAM_LATENCY` and the buffer size when computing total input
/// latency
pub const DEVICE_INPUT_LATENCY: Property<u32, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioDevicePropertyLatency, kAudioObjectPropertyScopeInput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// Frames of latency added by the device hardware on the output path
///
/// Does not include the I/O buffer size
/// Add this to `STREAM_LATENCY` and the buffer size when computing total output
/// latency
pub const DEVICE_OUTPUT_LATENCY: Property<u32, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioDevicePropertyLatency, kAudioObjectPropertyScopeOutput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The `AudioObjectID`s of all input streams on this device
///
/// Each stream covers one or more input channels
/// Listen to detect streams being added or removed
pub(crate) const DEVICE_INPUT_STREAMS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(kAudioDevicePropertyStreams, kAudioObjectPropertyScopeInput),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The `AudioObjectID`s of all output streams on this device
///
/// Each stream covers one or more output channels
/// Listen to detect streams being added or removed
pub(crate) const DEVICE_OUTPUT_STREAMS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(kAudioDevicePropertyStreams, kAudioObjectPropertyScopeOutput),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The PID of the process that currently holds exclusive access to this device, or `-1` if none
///
/// Write the calling process's PID to claim hog mode (exclusive access),
/// preventing all other clients from using the device
/// Write `-1` to release it
/// Listen to detect when another process takes or releases exclusive access
pub const DEVICE_HOG_MODE: Property<HogMode, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioDevicePropertyHogMode, kAudioObjectPropertyScopeGlobal),
        PropertySize::Known(size_of::<i32>() as u32),
        read_hog_mode,
        encode_hog_mode,
    );

// ---- Device core constants (AudioHardwareBase.h) ----

/// Bundle ID of the application responsible for configuring this device
///
/// Typically a manufacturer-supplied control panel
/// If present, this app should be launched when the user requests device
/// settings
/// Distinct from `DEVICE_HOG_MODE` — this identifies the configuration app, not
/// the exclusive-access holder
pub const DEVICE_CONFIGURATION_APPLICATION: Property<
    String,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyConfigurationApplication,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// A persistent identifier shared by all hardware units of the same model
///
/// Where `DEVICE_UID` is unique per physical unit, this is the same for every
/// device of the same type
/// Useful for applying model-specific settings without targeting a particular
/// unit
pub const DEVICE_MODEL_UID: Property<String, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyModelUID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// A four-character code describing how the device connects to the system
///
/// Matches one of the `kAudioDeviceTransportType*` constants — e.g. USB,
/// FireWire, Bluetooth, PCI, or Built-In
/// Useful for filtering devices by connection type or adjusting latency
/// expectations
pub const DEVICE_TRANSPORT_TYPE: Property<TransportType, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyTransportType,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_transport_type,
        encode_transport_type,
    );

/// `AudioObjectID`s of other devices sharing the same underlying transport or clock
///
/// For example, the separate input and output sides of a USB interface that
/// appear as two logical devices will list each other here
/// Useful for coordinating clock settings across related devices
pub const DEVICE_RELATED_DEVICES: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyRelatedDevices,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// An opaque integer grouping devices that share the same hardware clock
///
/// Two devices with the same non-zero value are phase-locked to each other
/// and can be used together without sample-rate conversion
/// A value of `0` means the device is not part of any shared clock domain
pub const DEVICE_CLOCK_DOMAIN: Property<u32, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyClockDomain,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// Whether this device is eligible to be selected as the system default device
///
/// Some devices — such as aggregate devices or certain virtual devices — cannot
/// serve as the system default even though they are usable programmatically
pub const DEVICE_CAN_BE_DEFAULT: Property<bool, Device, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyDeviceCanBeDefaultDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether this device is eligible to be selected as the system default device
///
/// Some devices — such as aggregate devices or certain virtual devices — cannot
/// serve as the system default even though they are usable programmatically
///
/// Input scoped
pub const DEVICE_INPUT_CAN_BE_DEFAULT: Property<bool, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyDeviceCanBeDefaultDevice,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether this device is eligible to be selected as the system default device
///
/// Some devices — such as aggregate devices or certain virtual devices — cannot
/// serve as the system default even though they are usable programmatically
///
/// Output scoped
pub const DEVICE_OUTPUT_CAN_BE_DEFAULT: Property<bool, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyDeviceCanBeDefaultDevice,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether this device can be selected as the system sound output device
///
/// This is a separate designation from the standard default output
/// The system sound output is used for UI alerts and notifications, and a
/// device can be eligible for one but not the other
pub const DEVICE_CAN_BE_DEFAULT_SYSTEM: Property<bool, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyDeviceCanBeDefaultSystemDevice,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Extra frames the hardware adds as a safety margin to prevent glitches
///
/// This is a fixed hardware characteristic beyond the declared buffer size
/// Add this to the buffer size and `DEVICE_INPUT_LATENCY` or
/// `DEVICE_OUTPUT_LATENCY` when computing absolute end-to-end latency
pub const DEVICE_SAFETY_OFFSET_INPUT: Property<u32, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertySafetyOffset,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// Extra frames the hardware adds as a safety margin to prevent glitches
///
/// This is a fixed hardware characteristic beyond the declared buffer size
/// Add this to the buffer size and `DEVICE_INPUT_LATENCY` or
/// `DEVICE_OUTPUT_LATENCY` when computing absolute end-to-end latency
pub const DEVICE_SAFETY_OFFSET_OUTPUT: Property<u32, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertySafetyOffset,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// Whether this device is intentionally hidden from user-facing device lists
///
/// Hidden devices are still fully functional but should not be presented to
/// the user in UI
/// Typically set on virtual or internal routing devices
pub const DEVICE_IS_HIDDEN: Property<bool, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyIsHidden,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The path to an image file that represents the device
///
/// Not all devices provide one
pub const DEVICE_ICON: Property<PathBuf, Device, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioDevicePropertyIcon, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_path,
    encode_path,
);

/// The `AudioObjectID`s of the device's controls (volume, mute, data source, ...)
///
/// Listen to detect controls being added or removed, after which any cached
/// control IDs must be fetched again
pub const DEVICE_CONTROL_LIST: Property<Vec<AudioObjectID>, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioObjectPropertyControlList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// Notification property carrying an error raised by the device's HAL plug-in
///
/// The value is an `OSStatus`
/// Listen to hear about errors the driver reports outside of a property call
pub const DEVICE_PLUGIN: Property<i32, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioDevicePropertyPlugIn, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<i32>() as u32),
    read_i32,
    encode_i32,
);

/// Notification property that fires when the device has changed so much that
/// everything about it should be read again
///
/// The value itself carries no meaning
pub const DEVICE_HAS_CHANGED: Property<u32, Device, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyDeviceHasChanged,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The UID of the clock device currently serving as this device's time base
pub const DEVICE_CLOCK_DEVICE: Property<String, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyClockDevice,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// Whether the system should save the device's control settings and restore
/// them when it next appears
pub const DEVICE_WANTS_CONTROLS_RESTORED: Property<bool, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyWantsControlsRestored,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the system should save the device's stream formats and restore them
/// when it next appears
pub const DEVICE_WANTS_STREAM_FORMATS_RESTORED: Property<bool, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyWantsStreamFormatsRestored,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The number of frames between the time stamps the device's clock produces
///
/// This is usually the size of the hardware's ring buffer
pub const DEVICE_ZERO_TIME_STAMP_PERIOD: Property<u32, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyZeroTimeStampPeriod,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// How the HAL filters the time stamps from the device's clock
pub const DEVICE_CLOCK_ALGORITHM: Property<ClockAlgorithm, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyClockAlgorithm,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_clock_algorithm,
        encode_clock_algorithm,
    );

/// Whether the device's clock runs at a steady rate
///
/// `false` means its time stamps may jump, so the HAL filters them more
/// loosely
pub const DEVICE_CLOCK_IS_STABLE: Property<bool, Device, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyClockIsStable,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The pair of channel indices the device prefers to use for stereo output or input
///
/// The first element is the left channel index, the second is right
/// Typically `[1, 2]` but may differ on multi-channel devices
/// Write to override the preferred stereo mapping
pub const DEVICE_PREFERRED_CHANNELS_FOR_STEREO: Property<
    ChannelPair,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPreferredChannelsForStereo,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<[u32; 2]>() as u32),
    read_channel_pair,
    encode_channel_pair,
);

/// The pair of channel indices the device prefers to use for stereo output or input
///
/// The first element is the left channel index, the second is right
/// Typically `[1, 2]` but may differ on multi-channel devices
/// Write to override the preferred stereo mapping
///
/// Input scoped
pub const DEVICE_INPUT_PREFERRED_CHANNELS_FOR_STEREO: Property<
    ChannelPair,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPreferredChannelsForStereo,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<[u32; 2]>() as u32),
    read_channel_pair,
    encode_channel_pair,
);

/// The pair of channel indices the device prefers to use for stereo output or input
///
/// The first element is the left channel index, the second is right
/// Typically `[1, 2]` but may differ on multi-channel devices
/// Write to override the preferred stereo mapping
///
/// Output scoped
pub const DEVICE_OUTPUT_PREFERRED_CHANNELS_FOR_STEREO: Property<
    ChannelPair,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPreferredChannelsForStereo,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<[u32; 2]>() as u32),
    read_channel_pair,
    encode_channel_pair,
);

/// The speaker each output channel feeds, as set in Audio MIDI Setup's
/// "Configure Speakers"
///
/// Apps read this to decide which channel carries which part of a
/// multichannel mix
/// Write a layout with one [`ChannelLabel`] per channel
/// (use `UNUSED` for spare channels) to change it
pub const DEVICE_PREFERRED_CHANNEL_LAYOUT_OUTPUT: Property<
    ChannelLayout,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPreferredChannelLayout,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_channel_layout,
    encode_channel_layout,
);

/// The speaker each input channel comes from
///
/// The input counterpart of [`DEVICE_PREFERRED_CHANNEL_LAYOUT_OUTPUT`]
pub const DEVICE_PREFERRED_CHANNEL_LAYOUT_INPUT: Property<
    ChannelLayout,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPreferredChannelLayout,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_channel_layout,
    encode_channel_layout,
);

/// The number of channels in each of the device's streams, in stream order
///
/// This matches the buffers an `IOProc` receives
/// Listen to detect streams or channels being added or removed
///
/// Input scoped
pub const DEVICE_INPUT_STREAM_CONFIGURATION: Property<
    Vec<u32>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyStreamConfiguration,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_buffer_list_channels,
    encode_buffer_list_channels,
);

/// The number of channels in each of the device's streams, in stream order
///
/// This matches the buffers an `IOProc` receives
/// Listen to detect streams or channels being added or removed
///
/// Output scoped
pub const DEVICE_OUTPUT_STREAM_CONFIGURATION: Property<
    Vec<u32>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyStreamConfiguration,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_buffer_list_channels,
    encode_buffer_list_channels,
);

// ---- Device convenience constants (AudioHardware.h) ----

/// Notification property that fires when the device's I/O cycle misses its deadline
///
/// The value itself carries no meaning — listen to this property to detect CPU
/// overload events in real time
/// A sustained stream of notifications indicates the buffer size is too small
/// for the current CPU load
pub const DEVICE_PROCESSOR_OVERLOAD: Property<u32, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDeviceProcessorOverload,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// Notification property that fires when the device's I/O cycle stops unexpectedly
///
/// Indicates a hardware fault, driver crash, or other abnormal termination
/// The value itself carries no meaning — listen to detect abnormal stops so
/// your app can recover or report the failure
pub const DEVICE_IO_STOPPED_ABNORMALLY: Property<u32, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyIOStoppedAbnormally,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The fraction of each I/O cycle, from `0.0` to `1.0`, the HAL may use for scheduling
///
/// Values below `1.0` leave headroom for other real-time work on the same
/// thread
/// Reduce this if your audio callback shares a thread with other time-critical
/// tasks
pub const DEVICE_IO_CYCLE_USAGE: Property<f32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyIOCycleUsage,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// Non-zero if the device delivers I/O cycles with varying frame counts
///
/// When set, `DEVICE_BUFFER_FRAME_SIZE` is ignored and the actual frame count
/// is supplied per cycle
/// Your `IOProc` must handle whatever count the hardware delivers rather than
/// assuming a fixed size
pub const DEVICE_USES_VARIABLE_BUFFER_FRAME_SIZES: Property<
    u32,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyUsesVariableBufferFrameSizes,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// Whether the system silences this process's input from the device
///
/// Other processes still hear the device normally
/// Has no effect on aggregate devices, only real ones
///
/// Input scoped
pub const DEVICE_PROCESS_MUTE: Property<bool, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyProcessMute,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether voice activity detection runs on the device's input
///
/// Detection keeps working while the input is muted with
/// `DEVICE_PROCESS_MUTE`, but not with a hardware mute
/// Read the result from `DEVICE_VOICE_ACTIVITY_DETECTION_STATE`
///
/// Input scoped
pub const DEVICE_VOICE_ACTIVITY_DETECTION_ENABLE: Property<
    bool,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyVoiceActivityDetectionEnable,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether a voice is currently detected on the device's input
///
/// Always `false` unless `DEVICE_VOICE_ACTIVITY_DETECTION_ENABLE` is on and
/// input is running
/// Listen to it rather than polling
///
/// Input scoped
pub const DEVICE_VOICE_ACTIVITY_DETECTION_STATE: Property<
    bool,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyVoiceActivityDetectionState,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The volume of the specified channel as a linear scalar (`0.0` = silence, `1.0` = full scale)
///
/// Linear scaling is suitable for mathematical operations but not perceptually
/// uniform — prefer `DEVICE_VOLUME_DECIBELS` for UI controls
/// Listen to detect volume changes made by other processes or system UI
pub const DEVICE_GLOBAL_VOLUME_SCALAR: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeScalar,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The volume of the specified channel as a linear scalar (`0.0` = silence, `1.0` = full scale)
/// Only affects a devices input stream
///
/// Linear scaling is suitable for mathematical operations but not perceptually
/// uniform — prefer `DEVICE_VOLUME_DECIBELS` for UI controls
/// Listen to detect volume changes made by other processes or system UI
pub const DEVICE_INPUT_VOLUME_SCALAR: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeScalar,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The volume of the specified channel as a linear scalar (`0.0` = silence, `1.0` = full scale)
/// Only affects a devices output stream
///
/// Linear scaling is suitable for mathematical operations but not perceptually
/// uniform — prefer `DEVICE_VOLUME_DECIBELS` for UI controls
/// Listen to detect volume changes made by other processes or system UI
pub const DEVICE_OUTPUT_VOLUME_SCALAR: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeScalar,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The volume of the specified channel in dBFS (`0.0` = full scale, negative = attenuation)
///
/// dB steps are perceptually uniform, making this the preferred representation
/// for UI controls
/// See `DEVICE_VOLUME_RANGE_DECIBELS` for the valid range on this channel
pub const DEVICE_VOLUME_DECIBELS: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeDecibels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The volume of the specified channel in dBFS (`0.0` = full scale, negative = attenuation)
///
/// dB steps are perceptually uniform, making this the preferred representation
/// for UI controls
/// See `DEVICE_VOLUME_RANGE_DECIBELS` for the valid range on this channel
///
/// Output scoped
pub const DEVICE_OUTPUT_VOLUME_DECIBELS: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeDecibels,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The volume of the specified channel in dBFS (`0.0` = full scale, negative = attenuation)
///
/// dB steps are perceptually uniform, making this the preferred representation
/// for UI controls
/// See `DEVICE_VOLUME_RANGE_DECIBELS` for the valid range on this channel
///
/// Input scoped
pub const DEVICE_INPUT_VOLUME_DECIBELS: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeDecibels,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The minimum and maximum volume values in dB that the specified channel supports
///
/// Use this to set the bounds of a volume slider
/// The minimum is typically a large negative number representing near-silence
/// rather than true `-inf dB`
pub const DEVICE_VOLUME_RANGE_DECIBELS: Property<DBRange, Device, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeRangeDecibels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<AudioValueRange>() as u32),
        read_db_range,
        encode_db_range,
    );

/// The minimum and maximum volume values in dB that the specified channel supports
///
/// Use this to set the bounds of a volume slider
/// The minimum is typically a large negative number representing near-silence
/// rather than true `-inf dB`
///
/// Output scoped
pub const DEVICE_OUTPUT_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeRangeDecibels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// The minimum and maximum volume values in dB that the specified channel supports
///
/// Use this to set the bounds of a volume slider
/// The minimum is typically a large negative number representing near-silence
/// rather than true `-inf dB`
///
/// Input scoped
pub const DEVICE_INPUT_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeRangeDecibels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// Translates a linear scalar volume to its dB equivalent for the specified channel
///
/// The hardware applies its own non-linear mapping, so this gives a more
/// accurate conversion than a generic formula
/// Set the element to the channel and read back the converted dB value
pub const DEVICE_VOLUME_SCALAR_TO_DECIBELS: Property<f32, Device, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeScalarToDecibels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// Translates a linear scalar volume to its dB equivalent for the specified channel
///
/// The hardware applies its own non-linear mapping, so this gives a more
/// accurate conversion than a generic formula
/// Set the element to the channel and read back the converted dB value
///
/// Output scoped
pub const DEVICE_OUTPUT_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeScalarToDecibels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a linear scalar volume to its dB equivalent for the specified channel
///
/// The hardware applies its own non-linear mapping, so this gives a more
/// accurate conversion than a generic formula
/// Set the element to the channel and read back the converted dB value
///
/// Input scoped
pub const DEVICE_INPUT_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeScalarToDecibels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a dB volume to its linear scalar equivalent for the specified channel
///
/// The hardware applies its own non-linear mapping, so this gives a more
/// accurate conversion than a generic formula
/// Set the element to the channel and read back the converted scalar
pub const DEVICE_VOLUME_DECIBELS_TO_SCALAR: Property<f32, Device, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyVolumeDecibelsToScalar,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// Translates a dB volume to its linear scalar equivalent for the specified channel
///
/// The hardware applies its own non-linear mapping, so this gives a more
/// accurate conversion than a generic formula
/// Set the element to the channel and read back the converted scalar
///
/// Output scoped
pub const DEVICE_OUTPUT_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeDecibelsToScalar,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a dB volume to its linear scalar equivalent for the specified channel
///
/// The hardware applies its own non-linear mapping, so this gives a more
/// accurate conversion than a generic formula
/// Set the element to the channel and read back the converted scalar
///
/// Input scoped
pub const DEVICE_INPUT_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeDecibelsToScalar,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The stereo pan position of the specified channel (`0.0` = full left, `1.0` = full right)
///
/// The channel indices between which the signal is panned are reported by
/// `DEVICE_STEREO_PAN_CHANNELS`
/// Not all devices or channels support panning
pub const DEVICE_STEREO_PAN: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyStereoPan,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The stereo pan position of the specified channel (`0.0` = full left, `1.0` = full right)
///
/// The channel indices between which the signal is panned are reported by
/// `DEVICE_INPUT_STEREO_PAN_CHANNELS`
/// Not all devices or channels support panning
///
/// Input scoped
pub const DEVICE_INPUT_STEREO_PAN: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyStereoPan,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The stereo pan position of the specified channel (`0.0` = full left, `1.0` = full right)
///
/// The channel indices between which the signal is panned are reported by
/// `DEVICE_OUTPUT_STEREO_PAN_CHANNELS`
/// Not all devices or channels support panning
///
/// Output scoped
pub const DEVICE_OUTPUT_STEREO_PAN: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyStereoPan,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The pair of channel indices between which `DEVICE_STEREO_PAN` applies
///
/// The first element is the left channel and the second is right
/// Use these indices when displaying which channels are affected by the pan
/// control
pub const DEVICE_STEREO_PAN_CHANNELS: Property<ChannelPair, Device, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyStereoPanChannels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<[u32; 2]>() as u32),
        read_channel_pair,
        encode_channel_pair,
    );

/// The pair of channel indices between which `DEVICE_INPUT_STEREO_PAN` applies
///
/// The first element is the left channel and the second is right
/// Use these indices when displaying which channels are affected by the pan
/// control
///
/// Input scoped
pub const DEVICE_INPUT_STEREO_PAN_CHANNELS: Property<
    ChannelPair,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStereoPanChannels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<[u32; 2]>() as u32),
    read_channel_pair,
    encode_channel_pair,
);

/// The pair of channel indices between which `DEVICE_OUTPUT_STEREO_PAN` applies
///
/// The first element is the left channel and the second is right
/// Use these indices when displaying which channels are affected by the pan
/// control
///
/// Output scoped
pub const DEVICE_OUTPUT_STEREO_PAN_CHANNELS: Property<
    ChannelPair,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStereoPanChannels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<[u32; 2]>() as u32),
    read_channel_pair,
    encode_channel_pair,
);

/// Whether the specified channel is muted
///
/// When muted the channel produces silence regardless of its volume setting
/// Listen to detect mute changes made by other processes or hardware buttons
pub const DEVICE_GLOBAL_MUTE: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertyMute, kAudioObjectPropertyScopeGlobal),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the specified channel is muted
///
/// When muted the channel produces silence regardless of its volume setting
/// Listen to detect mute changes made by other processes or hardware buttons
pub const DEVICE_OUTPUT_MUTE: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertyMute, kAudioObjectPropertyScopeOutput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the specified channel is muted
///
/// When muted the channel produces silence regardless of its volume setting
/// Listen to detect mute changes made by other processes or hardware buttons
pub const DEVICE_INPUT_MUTE: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertyMute, kAudioObjectPropertyScopeInput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the specified channel is soloed
///
/// When any channel is soloed, all non-soloed channels on the same device are
/// silenced
/// Typically used in monitoring contexts on multi-channel interfaces
pub const DEVICE_SOLO: Property<bool, Device, ReadWrite, Listenable, NeedElement> = Property::new(
    address(kAudioDevicePropertySolo, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the specified channel is soloed
///
/// When any channel is soloed, all non-soloed channels on the same device are
/// silenced
/// Typically used in monitoring contexts on multi-channel interfaces
///
/// Input scoped
pub const DEVICE_INPUT_SOLO: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertySolo, kAudioObjectPropertyScopeInput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the specified channel is soloed
///
/// When any channel is soloed, all non-soloed channels on the same device are
/// silenced
/// Typically used in monitoring contexts on multi-channel interfaces
///
/// Output scoped
pub const DEVICE_OUTPUT_SOLO: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertySolo, kAudioObjectPropertyScopeOutput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether phantom power (+48V) is enabled on the specified input channel
///
/// Required by condenser microphones
/// Should be left off for dynamic microphones, ribbon microphones, and
/// line-level sources, as it can damage some equipment
pub const DEVICE_PHANTOM_POWER: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPhantomPower,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether phantom power (+48V) is enabled on the specified input channel
///
/// Required by condenser microphones
/// Should be left off for dynamic microphones, ribbon microphones, and
/// line-level sources, as it can damage some equipment
///
/// Input scoped
pub const DEVICE_INPUT_PHANTOM_POWER: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPhantomPower,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the polarity of the signal on the specified channel is inverted (180° phase flip)
///
/// Used to correct phase cancellation when combining signals from multiple
/// microphones placed on opposite sides of a source
pub const DEVICE_PHASE_INVERT: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPhaseInvert,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the polarity of the signal on the specified channel is inverted (180° phase flip)
///
/// Used to correct phase cancellation when combining signals from multiple
/// microphones placed on opposite sides of a source
///
/// Input scoped
pub const DEVICE_INPUT_PHASE_INVERT: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPhaseInvert,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the polarity of the signal on the specified channel is inverted (180° phase flip)
///
/// Used to correct phase cancellation when combining signals from multiple
/// microphones placed on opposite sides of a source
///
/// Output scoped
pub const DEVICE_OUTPUT_PHASE_INVERT: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPhaseInvert,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the clip indicator for the specified channel is lit
///
/// `true` means the signal has exceeded full scale at some point since the
/// last reset
/// Writing `false` clears the indicator; writing `true` has no effect on most
/// hardware
pub const DEVICE_CLIP_LIGHT: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyClipLight,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the clip indicator for the specified channel is lit
///
/// `true` means the signal has exceeded full scale at some point since the
/// last reset
/// Writing `false` clears the indicator; writing `true` has no effect on most
/// hardware
///
/// Input scoped
pub const DEVICE_INPUT_CLIP_LIGHT: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyClipLight,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the clip indicator for the specified channel is lit
///
/// `true` means the signal has exceeded full scale at some point since the
/// last reset
/// Writing `false` clears the indicator; writing `true` has no effect on most
/// hardware
///
/// Output scoped
pub const DEVICE_OUTPUT_CLIP_LIGHT: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyClipLight,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the talkback path is active on the specified channel
///
/// Talkback routes a monitor mix or microphone signal back to performers
/// in a recording scenario, allowing the engineer to communicate with the
/// talent without interrupting the recording
pub const DEVICE_TALKBACK: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyTalkback,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the talkback path is active on the specified channel
///
/// Talkback routes a monitor mix or microphone signal back to performers
/// in a recording scenario, allowing the engineer to communicate with the
/// talent without interrupting the recording
///
/// Input scoped
pub const DEVICE_INPUT_TALKBACK: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertyTalkback, kAudioObjectPropertyScopeInput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the talkback path is active on the specified channel
///
/// Talkback routes a monitor mix or microphone signal back to performers
/// in a recording scenario, allowing the engineer to communicate with the
/// talent without interrupting the recording
///
/// Output scoped
pub const DEVICE_OUTPUT_TALKBACK: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyTalkback,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the listenback path is active on the specified channel
///
/// Listenback routes the performer's input back to the engineer's monitor
/// mix, letting the engineer hear exactly what the performer is sending
/// without switching source
pub const DEVICE_LISTENBACK: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyListenback,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the listenback path is active on the specified channel
///
/// Listenback routes the performer's input back to the engineer's monitor
/// mix, letting the engineer hear exactly what the performer is sending
/// without switching source
///
/// Input scoped
pub const DEVICE_INPUT_LISTENBACK: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyListenback,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the listenback path is active on the specified channel
///
/// Listenback routes the performer's input back to the engineer's monitor
/// mix, letting the engineer hear exactly what the performer is sending
/// without switching source
///
/// Output scoped
pub const DEVICE_OUTPUT_LISTENBACK: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyListenback,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether a physical cable is detected in the jack for the specified channel
///
/// Not all hardware supports per-jack detection — on devices that do not,
/// this may always return `true`
/// Listen to respond to plug/unplug events
pub const DEVICE_JACK_IS_CONNECTED: Property<bool, Device, ReadOnly, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyJackIsConnected,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether a physical cable is detected in the jack for the specified channel
///
/// Not all hardware supports per-jack detection — on devices that do not,
/// this may always return `true`
/// Listen to respond to plug/unplug events
///
/// Input scoped
pub const DEVICE_INPUT_JACK_IS_CONNECTED: Property<
    bool,
    Device,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyJackIsConnected,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether a physical cable is detected in the jack for the specified channel
///
/// Not all hardware supports per-jack detection — on devices that do not,
/// this may always return `true`
/// Listen to respond to plug/unplug events
///
/// Output scoped
pub const DEVICE_OUTPUT_JACK_IS_CONNECTED: Property<
    bool,
    Device,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyJackIsConnected,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The ID of the currently active input or output data source on the specified channel
///
/// Data sources represent physical signal paths — for example "Line In",
/// "Optical", or "Headphone"
/// Write a source ID from `DEVICE_DATA_SOURCES` to switch the active source
/// Listen for changes triggered by other processes or hardware switches
pub const DEVICE_DATA_SOURCE: Property<u32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyDataSource,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The ID of the currently active input or output data source on the specified channel
///
/// Data sources represent physical signal paths — for example "Line In",
/// "Optical", or "Headphone"
/// Write a source ID from `DEVICE_INPUT_DATA_SOURCES` to switch the active source
/// Listen for changes triggered by other processes or hardware switches
///
/// Input scoped
pub const DEVICE_INPUT_DATA_SOURCE: Property<u32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyDataSource,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The ID of the currently active input or output data source on the specified channel
///
/// Data sources represent physical signal paths — for example "Line In",
/// "Optical", or "Headphone"
/// Write a source ID from `DEVICE_OUTPUT_DATA_SOURCES` to switch the active source
/// Listen for changes triggered by other processes or hardware switches
///
/// Output scoped
pub const DEVICE_OUTPUT_DATA_SOURCE: Property<u32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyDataSource,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// All data source IDs available on the specified channel
///
/// Use `DEVICE_DATA_SOURCE_NAME` to get a display label for each ID, and
/// write one of these IDs to `DEVICE_DATA_SOURCE` to switch the active source
pub const DEVICE_DATA_SOURCES: Property<Vec<AudioObjectID>, Device, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyDataSources,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// All data source IDs available on the specified channel
///
/// Use `DEVICE_INPUT_DATA_SOURCE_NAME` to get a display label for each ID, and
/// write one of these IDs to `DEVICE_INPUT_DATA_SOURCE` to switch the active source
///
/// Input scoped
pub const DEVICE_INPUT_DATA_SOURCES: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSources,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// All data source IDs available on the specified channel
///
/// Use `DEVICE_OUTPUT_DATA_SOURCE_NAME` to get a display label for each ID, and
/// write one of these IDs to `DEVICE_OUTPUT_DATA_SOURCE` to switch the active source
///
/// Output scoped
pub const DEVICE_OUTPUT_DATA_SOURCES: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSources,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The display name of a data source, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the source ID
/// Use the IDs from `DEVICE_DATA_SOURCES` to resolve names for all available
/// sources
pub const DEVICE_DATA_SOURCE_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceNameForIDCFString,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The display name of a data source, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the source ID
/// Use the IDs from `DEVICE_INPUT_DATA_SOURCES` to resolve names for all available
/// sources
///
/// Input scoped
pub const DEVICE_INPUT_DATA_SOURCE_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceNameForIDCFString,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The display name of a data source, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the source ID
/// Use the IDs from `DEVICE_OUTPUT_DATA_SOURCES` to resolve names for all available
/// sources
///
/// Output scoped
pub const DEVICE_OUTPUT_DATA_SOURCE_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceNameForIDCFString,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The kind of a data source, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the source ID
/// The kind is a four-character code, typically a transport type
pub const DEVICE_DATA_SOURCE_KIND: Property<
    ValueTranslation<u32, u32>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceKindForID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_id_translation,
    encode_id_to_id_translation,
);

/// The kind of a data source, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the source ID
/// The kind is a four-character code, typically a transport type
///
/// Input scoped
pub const DEVICE_INPUT_DATA_SOURCE_KIND: Property<
    ValueTranslation<u32, u32>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceKindForID,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_id_translation,
    encode_id_to_id_translation,
);

/// The kind of a data source, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the source ID
/// The kind is a four-character code, typically a transport type
///
/// Output scoped
pub const DEVICE_OUTPUT_DATA_SOURCE_KIND: Property<
    ValueTranslation<u32, u32>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceKindForID,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_id_translation,
    encode_id_to_id_translation,
);

/// The ID of the clock source the device is currently synchronised to
///
/// Examples include "Internal", "S/PDIF", or "Word Clock"
/// Write a source ID from `DEVICE_CLOCK_SOURCES` to switch the active clock
/// Listen to detect clock source changes, which also trigger a sample-rate
/// notification
pub const DEVICE_CLOCK_SOURCE: Property<u32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyClockSource,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// All clock source IDs available on this device
///
/// Use `DEVICE_CLOCK_SOURCE_NAME` to get a display label for each ID, and
/// write one of these IDs to `DEVICE_CLOCK_SOURCE` to switch the active clock
pub const DEVICE_CLOCK_SOURCES: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyClockSources,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The display name of a clock source, looked up by its ID
///
/// Read it with `translate`, passing the source ID
/// Use the IDs from `DEVICE_CLOCK_SOURCES` to resolve names for all available
/// sources
pub const DEVICE_CLOCK_SOURCE_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyClockSourceNameForIDCFString,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The kind of a clock source, looked up by its ID
///
/// Read it with `translate`, passing the source ID
/// The kind is a four-character code, typically a transport type
pub const DEVICE_CLOCK_SOURCE_KIND: Property<
    ValueTranslation<u32, u32>,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyClockSourceKindForID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_id_translation,
    encode_id_to_id_translation,
);

/// The ID of the currently active play-through destination
///
/// Play-through routes the device's input signal directly to an output without
/// going through the client's audio graph
/// Write a destination ID from `DEVICE_PLAY_THRU_DESTINATIONS` to change it
pub const DEVICE_PLAY_THRU_DESTINATION: Property<u32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyPlayThruDestination,
            kAudioObjectPropertyScopePlayThrough,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// All play-through destination IDs available on this device
///
/// Use `DEVICE_PLAY_THRU_DESTINATION_NAME` to get a display label for each
/// ID, and write one to `DEVICE_PLAY_THRU_DESTINATION` to switch the active
/// destination
pub const DEVICE_PLAY_THRU_DESTINATIONS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruDestinations,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The display name of a play-through destination, looked up by its ID
///
/// Read it with `translate`, passing the destination ID
/// Use the IDs from `DEVICE_PLAY_THRU_DESTINATIONS` to resolve names for all
/// destinations
pub const DEVICE_PLAY_THRU_DESTINATION_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruDestinationNameForIDCFString,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// Whether play-through is on for the specified channel
///
/// Play-through routes the device's input straight to its output in hardware
pub const DEVICE_PLAY_THRU: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPlayThru,
            kAudioObjectPropertyScopePlayThrough,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the specified play-through channel is soloed
///
/// When any play-through channel is soloed, the others are silenced
pub const DEVICE_PLAY_THRU_SOLO: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPlayThruSolo,
            kAudioObjectPropertyScopePlayThrough,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The play-through volume of the specified channel as a linear scalar
/// (`0.0` = silence, `1.0` = full scale)
pub const DEVICE_PLAY_THRU_VOLUME_SCALAR: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruVolumeScalar,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The play-through volume of the specified channel in dBFS
///
/// See `DEVICE_PLAY_THRU_VOLUME_RANGE_DECIBELS` for the valid range
pub const DEVICE_PLAY_THRU_VOLUME_DECIBELS: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruVolumeDecibels,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The minimum and maximum play-through volume in dB for the specified channel
pub const DEVICE_PLAY_THRU_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruVolumeRangeDecibels,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// Translates a linear scalar play-through volume to its dB equivalent for the
/// specified channel
///
/// Use with `translate`, passing the scalar to convert
pub const DEVICE_PLAY_THRU_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruVolumeScalarToDecibels,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a dB play-through volume to its linear scalar equivalent for the
/// specified channel
///
/// Use with `translate`, passing the dB value to convert
pub const DEVICE_PLAY_THRU_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruVolumeDecibelsToScalar,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The play-through stereo pan position of the specified channel
/// (`0.0` = full left, `1.0` = full right)
pub const DEVICE_PLAY_THRU_STEREO_PAN: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPlayThruStereoPan,
            kAudioObjectPropertyScopePlayThrough,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The pair of channels between which `DEVICE_PLAY_THRU_STEREO_PAN` pans
pub const DEVICE_PLAY_THRU_STEREO_PAN_CHANNELS: Property<
    ChannelPair,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruStereoPanChannels,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<[u32; 2]>() as u32),
    read_channel_pair,
    encode_channel_pair,
);

/// The ID of the nominal line level selected for the specified channel
///
/// Sets the expected signal level for connected equipment — for example
/// "+4 dBu" for professional gear or "-10 dBV" for consumer gear
/// Write a level ID from `DEVICE_CHANNEL_NOMINAL_LINE_LEVELS` to change it
pub const DEVICE_CHANNEL_NOMINAL_LINE_LEVEL: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevel,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The ID of the nominal line level selected for the specified channel
///
/// Sets the expected signal level for connected equipment — for example
/// "+4 dBu" for professional gear or "-10 dBV" for consumer gear
/// Write a level ID from `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVELS` to change it
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevel,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The ID of the nominal line level selected for the specified channel
///
/// Sets the expected signal level for connected equipment — for example
/// "+4 dBu" for professional gear or "-10 dBV" for consumer gear
/// Write a level ID from `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVELS` to change it
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevel,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// All nominal line level IDs available on the specified channel
///
/// Use `DEVICE_CHANNEL_NOMINAL_LINE_LEVEL_NAME` to get a display label for
/// each ID, and write one to `DEVICE_CHANNEL_NOMINAL_LINE_LEVEL` to change the
/// active level
pub const DEVICE_CHANNEL_NOMINAL_LINE_LEVELS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevels,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// All nominal line level IDs available on the specified channel
///
/// Use `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME` to get a display label for
/// each ID, and write one to `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL` to change the
/// active level
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVELS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// All nominal line level IDs available on the specified channel
///
/// Use `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME` to get a display label for
/// each ID, and write one to `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL` to change the
/// active level
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVELS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The display name of a nominal line level, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the level ID
/// Use the IDs from `DEVICE_CHANNEL_NOMINAL_LINE_LEVELS`
pub const DEVICE_CHANNEL_NOMINAL_LINE_LEVEL_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevelNameForIDCFString,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The display name of a nominal line level, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the level ID
/// Use the IDs from `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVELS`
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevelNameForIDCFString,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The display name of a nominal line level, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the level ID
/// Use the IDs from `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVELS`
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevelNameForIDCFString,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The ID of the high-pass filter setting currently active on the specified channel
///
/// A high-pass filter cuts low-frequency rumble from microphone inputs
/// Write a setting ID from `DEVICE_HIGH_PASS_FILTER_SETTINGS` to change the
/// cutoff frequency or disable the filter
pub const DEVICE_HIGH_PASS_FILTER_SETTING: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSetting,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The ID of the high-pass filter setting currently active on the specified channel
///
/// A high-pass filter cuts low-frequency rumble from microphone inputs
/// Write a setting ID from `DEVICE_INPUT_HIGH_PASS_FILTER_SETTINGS` to change the
/// cutoff frequency or disable the filter
///
/// Input scoped
pub const DEVICE_INPUT_HIGH_PASS_FILTER_SETTING: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSetting,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The ID of the high-pass filter setting currently active on the specified channel
///
/// A high-pass filter cuts low-frequency rumble from microphone inputs
/// Write a setting ID from `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTINGS` to change the
/// cutoff frequency or disable the filter
///
/// Output scoped
pub const DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSetting,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// All high-pass filter setting IDs available on the specified channel
///
/// Use `DEVICE_HIGH_PASS_FILTER_SETTING_NAME` to get a display label for each
/// ID, and write one to `DEVICE_HIGH_PASS_FILTER_SETTING` to change the active
/// setting
pub const DEVICE_HIGH_PASS_FILTER_SETTINGS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettings,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// All high-pass filter setting IDs available on the specified channel
///
/// Use `DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME` to get a display label for each
/// ID, and write one to `DEVICE_INPUT_HIGH_PASS_FILTER_SETTING` to change the active
/// setting
///
/// Input scoped
pub const DEVICE_INPUT_HIGH_PASS_FILTER_SETTINGS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettings,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// All high-pass filter setting IDs available on the specified channel
///
/// Use `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME` to get a display label for each
/// ID, and write one to `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING` to change the active
/// setting
///
/// Output scoped
pub const DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTINGS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettings,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The display name of a high-pass filter setting, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the setting ID
/// Use the IDs from `DEVICE_HIGH_PASS_FILTER_SETTINGS`
pub const DEVICE_HIGH_PASS_FILTER_SETTING_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettingNameForIDCFString,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The display name of a high-pass filter setting, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the setting ID
/// Use the IDs from `DEVICE_INPUT_HIGH_PASS_FILTER_SETTINGS`
///
/// Input scoped
pub const DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettingNameForIDCFString,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The display name of a high-pass filter setting, looked up by its ID
///
/// Provide the channel as the element and read it with `translate`, passing
/// the setting ID
/// Use the IDs from `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTINGS`
///
/// Output scoped
pub const DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettingNameForIDCFString,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_string_translation,
    encode_id_to_string_translation,
);

/// The LFE (subwoofer) channel volume as a linear scalar (`0.0` = silence, `1.0` = full scale)
///
/// This controls the dedicated low-frequency effects channel separately from
/// the main channel volumes
/// See `DEVICE_GLOBAL_VOLUME_SCALAR`, `DEVICE_INPUT_VOLUME_SCALAR` and
/// `DEVICE_OUTPUT_VOLUME_SCALAR` for the main channels
pub const DEVICE_SUB_VOLUME_SCALAR: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertySubVolumeScalar,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The LFE (subwoofer) channel volume as a linear scalar (`0.0` = silence, `1.0` = full scale)
///
/// This controls the dedicated low-frequency effects channel separately from
/// the main channel volumes
/// See `DEVICE_GLOBAL_VOLUME_SCALAR`, `DEVICE_INPUT_VOLUME_SCALAR` and
/// `DEVICE_OUTPUT_VOLUME_SCALAR` for the main channels
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_VOLUME_SCALAR: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeScalar,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The LFE (subwoofer) channel volume in dBFS
///
/// Controls the dedicated low-frequency effects channel
/// See `DEVICE_SUB_VOLUME_RANGE_DECIBELS` for the valid range on this device
pub const DEVICE_SUB_VOLUME_DECIBELS: Property<f32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertySubVolumeDecibels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The LFE (subwoofer) channel volume in dBFS
///
/// Controls the dedicated low-frequency effects channel
/// See `DEVICE_OUTPUT_SUB_VOLUME_RANGE_DECIBELS` for the valid range on this device
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_VOLUME_DECIBELS: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The minimum and maximum LFE channel volume values in dB that the device supports
pub const DEVICE_SUB_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeRangeDecibels,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// The minimum and maximum LFE channel volume values in dB that the device supports
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeRangeDecibels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// Translates a linear scalar LFE volume to its dB equivalent for the specified channel
///
/// Uses the hardware's own mapping, which may be non-linear
/// Set the element to the channel and read back the converted dB value
pub const DEVICE_SUB_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeScalarToDecibels,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a linear scalar LFE volume to its dB equivalent for the specified channel
///
/// Uses the hardware's own mapping, which may be non-linear
/// Set the element to the channel and read back the converted dB value
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeScalarToDecibels,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a dB LFE volume to its linear scalar equivalent for the specified channel
///
/// Uses the hardware's own mapping, which may be non-linear
/// Set the element to the channel and read back the converted scalar
pub const DEVICE_SUB_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibelsToScalar,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Translates a dB LFE volume to its linear scalar equivalent for the specified channel
///
/// Uses the hardware's own mapping, which may be non-linear
/// Set the element to the channel and read back the converted scalar
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibelsToScalar,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Whether the LFE (subwoofer) channel is muted
///
/// Mutes only the low-frequency effects channel, leaving the main channels
/// unaffected
/// See `DEVICE_GLOBAL_MUTE`, `DEVICE_INPUT_MUTE` and `DEVICE_OUTPUT_MUTE` for
/// per-channel muting
pub const DEVICE_SUB_MUTE: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertySubMute, kAudioObjectPropertyScopeGlobal),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the LFE (subwoofer) channel is muted
///
/// Mutes only the low-frequency effects channel, leaving the main channels
/// unaffected
/// See `DEVICE_GLOBAL_MUTE`, `DEVICE_INPUT_MUTE` and `DEVICE_OUTPUT_MUTE` for
/// per-channel muting
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_MUTE: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertySubMute, kAudioObjectPropertyScopeOutput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The `AudioObjectID`s of the objects the device owns on one side
///
/// Provide the class IDs to filter by as the qualifier
/// An empty list returns every owned object
///
/// Input scoped
pub const DEVICE_INPUT_OWNED_OBJECTS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NeedQualifier<Vec<u32>>,
> = Property::new(
    address(
        kAudioObjectPropertyOwnedObjects,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The `AudioObjectID`s of the objects the device owns on one side
///
/// Provide the class IDs to filter by as the qualifier
/// An empty list returns every owned object
///
/// Output scoped
pub const DEVICE_OUTPUT_OWNED_OBJECTS: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NeedQualifier<Vec<u32>>,
> = Property::new(
    address(
        kAudioObjectPropertyOwnedObjects,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The `AudioObjectID`s of every stream on the device, input and output
///
/// Listen to know when stream IDs you have kept are no longer valid
pub const DEVICE_STREAMS: Property<Vec<AudioObjectID>, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioDevicePropertyStreams, kAudioObjectPropertyScopeGlobal),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The channel layout the device prefers
///
/// Most devices only answer the scoped variants
///
/// Global scoped
pub const DEVICE_PREFERRED_CHANNEL_LAYOUT: Property<
    ChannelLayout,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPreferredChannelLayout,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_channel_layout,
    encode_channel_layout,
);

/// Which streams an I/O proc uses
///
/// A stream marked as unused reaches the I/O proc as a null buffer
/// Read it with `translate`, passing a value that names the I/O proc
/// The value must cover every stream of that direction
///
/// Input scoped
pub const DEVICE_INPUT_IO_PROC_STREAM_USAGE: Property<
    IOProcStreamUsage,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyIOProcStreamUsage,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_io_proc_stream_usage,
    encode_io_proc_stream_usage,
);

/// Which streams an I/O proc uses
///
/// A stream marked as unused reaches the I/O proc as a null buffer
/// Read it with `translate`, passing a value that names the I/O proc
/// The value must cover every stream of that direction
///
/// Output scoped
pub const DEVICE_OUTPUT_IO_PROC_STREAM_USAGE: Property<
    IOProcStreamUsage,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyIOProcStreamUsage,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_io_proc_stream_usage,
    encode_io_proc_stream_usage,
);

/// The OS workgroup the device's I/O thread belongs to
///
/// Join it from your own realtime threads so the system schedules them
/// against the same deadline
pub const DEVICE_IO_THREAD_OS_WORKGROUP: Property<OSWorkgroup, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyIOThreadOSWorkgroup,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_os_workgroup,
        encode_os_workgroup,
    );

/// Whether the system zeroes out this process's audio on the device
///
/// Doesn't apply to aggregate devices
///
/// Global scoped
pub const DEVICE_GLOBAL_PROCESS_MUTE: Property<bool, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyProcessMute,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the system zeroes out this process's audio on the device
///
/// Doesn't apply to aggregate devices
///
/// Output scoped
pub const DEVICE_OUTPUT_PROCESS_MUTE: Property<bool, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyProcessMute,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether voice activity detection runs on the device's input
///
/// Works with a process mute, but not with a hardware mute
///
/// Global scoped
pub const DEVICE_GLOBAL_VOICE_ACTIVITY_DETECTION_ENABLE: Property<
    bool,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyVoiceActivityDetectionEnable,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether a voice is currently detected
///
/// Always `false` while input isn't running or detection is disabled
/// Listen for changes instead of polling
///
/// Global scoped
pub const DEVICE_GLOBAL_VOICE_ACTIVITY_DETECTION_STATE: Property<
    bool,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyVoiceActivityDetectionState,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The UID of the output device to use as the echo cancellation reference
/// (macOS 27.0+)
///
/// Applies when this input device is used with voice activity detection
/// The system default output is used when it isn't set
///
/// Input scoped
pub const DEVICE_INPUT_SUGGESTED_REFERENCE_DEVICE: Property<
    String,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertySuggestedReferenceDevice,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The overall volume of the device, from `0.0` to `1.0`
///
/// Controls the main volume where the device has one, and otherwise moves the
/// preferred channels together while keeping their balance
///
/// Input scoped
pub const DEVICE_INPUT_VIRTUAL_MAIN_VOLUME: Property<f32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwareServiceDeviceProperty_VirtualMainVolume,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The overall volume of the device, from `0.0` to `1.0`
///
/// Controls the main volume where the device has one, and otherwise moves the
/// preferred channels together while keeping their balance
///
/// Output scoped
pub const DEVICE_OUTPUT_VIRTUAL_MAIN_VOLUME: Property<f32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwareServiceDeviceProperty_VirtualMainVolume,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The stereo balance of the device, from `0.0` (left) to `1.0` (right)
///
/// `0.5` gives both channels equal power
/// Only present on devices with a volume control for each channel
///
/// Input scoped
pub const DEVICE_INPUT_VIRTUAL_MAIN_BALANCE: Property<f32, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwareServiceDeviceProperty_VirtualMainBalance,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The stereo balance of the device, from `0.0` (left) to `1.0` (right)
///
/// `0.5` gives both channels equal power
/// Only present on devices with a volume control for each channel
///
/// Output scoped
pub const DEVICE_OUTPUT_VIRTUAL_MAIN_BALANCE: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwareServiceDeviceProperty_VirtualMainBalance,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Whether phantom power is enabled on the channel
///
/// Provide the channel as the element
///
/// Output scoped
pub const DEVICE_OUTPUT_PHANTOM_POWER: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyPhantomPower,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The volume of the LFE channel, from `0.0` to `1.0`
///
/// Provide the channel as the element
///
/// Input scoped
pub const DEVICE_INPUT_SUB_VOLUME_SCALAR: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeScalar,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The volume of the LFE channel in dB
///
/// Provide the channel as the element
///
/// Input scoped
pub const DEVICE_INPUT_SUB_VOLUME_DECIBELS: Property<
    f32,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The dB range of the LFE channel's volume
///
/// Provide the channel as the element
///
/// Input scoped
pub const DEVICE_INPUT_SUB_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeRangeDecibels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// Converts an LFE volume scalar to dB
///
/// Provide the channel as the element
/// Use with `translate`, passing the scalar to convert
///
/// Input scoped
pub const DEVICE_INPUT_SUB_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeScalarToDecibels,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Converts an LFE volume in dB to a scalar
///
/// Provide the channel as the element
/// Use with `translate`, passing the dB value to convert
///
/// Input scoped
pub const DEVICE_INPUT_SUB_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibelsToScalar,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Whether the LFE channel is muted
///
/// Provide the channel as the element
///
/// Input scoped
pub const DEVICE_INPUT_SUB_MUTE: Property<bool, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioDevicePropertySubMute, kAudioObjectPropertyScopeInput),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The curve the HAL uses to convert between dB and scalar volumes
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio, with no replacement
///
/// Input scoped
pub const DEVICE_INPUT_VOLUME_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

/// The curve the HAL uses to convert between dB and scalar volumes
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio, with no replacement
///
/// Output scoped
pub const DEVICE_OUTPUT_VOLUME_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyVolumeDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

/// The curve the HAL uses to convert between dB and scalar play-through
/// volumes
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio, with no replacement
pub const DEVICE_PLAY_THRU_VOLUME_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruVolumeDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

/// The curve the HAL uses to convert between dB and scalar LFE volumes
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio, with no replacement
///
/// Input scoped
pub const DEVICE_INPUT_SUB_VOLUME_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

/// The curve the HAL uses to convert between dB and scalar LFE volumes
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio, with no replacement
///
/// Output scoped
pub const DEVICE_OUTPUT_SUB_VOLUME_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertySubVolumeDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

/// Whether the device claims ownership of an attached iSub
///
/// Only on built-in devices and USB devices using the class compliant driver
///
/// Deprecated by CoreAudio, with no replacement
pub const DEVICE_DRIVER_SHOULD_OWN_ISUB: Property<bool, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyDriverShouldOwniSub,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The name of the device as a C string
///
/// Deprecated by CoreAudio: use `DEVICE_NAME` instead
pub const DEVICE_NAME_C_STRING: Property<String, Device, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioDevicePropertyDeviceName,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// The manufacturer of the device as a C string
///
/// Deprecated by CoreAudio: use `OBJECT_MANUFACTURER` instead
pub const DEVICE_MANUFACTURER_C_STRING: Property<String, Device, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertyDeviceManufacturer,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_c_string,
        encode_c_string,
    );

/// The buffers registered for reading input with `AudioDeviceRead`
///
/// Writing registers the buffers and reading unregisters them
///
/// Deprecated by CoreAudio: aggregate devices replace `AudioDeviceRead`
///
/// Input scoped
pub const DEVICE_INPUT_REGISTER_BUFFER_LIST: Property<
    RegisteredBufferList,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyRegisterBufferList,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_registered_buffer_list,
    encode_registered_buffer_list,
);

/// The buffers registered for reading input with `AudioDeviceRead`
///
/// Writing registers the buffers and reading unregisters them
///
/// Deprecated by CoreAudio: aggregate devices replace `AudioDeviceRead`
///
/// Output scoped
pub const DEVICE_OUTPUT_REGISTER_BUFFER_LIST: Property<
    RegisteredBufferList,
    Device,
    ReadWrite,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyRegisterBufferList,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_registered_buffer_list,
    encode_registered_buffer_list,
);

/// The size in bytes of the I/O buffer for the stream containing the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_BUFFER_FRAME_SIZE` instead
///
/// Input scoped
pub const DEVICE_INPUT_BUFFER_SIZE: Property<u32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyBufferSize,
            kAudioObjectPropertyScopeInput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The size in bytes of the I/O buffer for the stream containing the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_BUFFER_FRAME_SIZE` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_BUFFER_SIZE: Property<u32, Device, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(
            kAudioDevicePropertyBufferSize,
            kAudioObjectPropertyScopeOutput,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The smallest and largest I/O buffer, in bytes, for the stream containing
/// the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_BUFFER_FRAME_SIZE_RANGE` instead
///
/// Input scoped
pub const DEVICE_INPUT_BUFFER_SIZE_RANGE: Property<
    BufferByteSizeRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyBufferSizeRange,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_buffer_byte_size_range,
    encode_buffer_byte_size_range,
);

/// The smallest and largest I/O buffer, in bytes, for the stream containing
/// the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_BUFFER_FRAME_SIZE_RANGE` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_BUFFER_SIZE_RANGE: Property<
    BufferByteSizeRange,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyBufferSizeRange,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_buffer_byte_size_range,
    encode_buffer_byte_size_range,
);

/// The name of the channel as a C string
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_INPUT_ELEMENT_NAME` instead
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_NAME_C_STRING: Property<
    String,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelName,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// The name of the channel as a C string
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_OUTPUT_ELEMENT_NAME` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_NAME_C_STRING: Property<
    String,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelName,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// The category name of the channel as a C string
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_INPUT_ELEMENT_CATEGORY_NAME` instead
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_CATEGORY_NAME_C_STRING: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelCategoryName,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// The category name of the channel as a C string
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_OUTPUT_ELEMENT_CATEGORY_NAME` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_CATEGORY_NAME_C_STRING: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelCategoryName,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// The number name of the channel as a C string
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_INPUT_ELEMENT_NUMBER_NAME` instead
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_NUMBER_NAME_C_STRING: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNumberName,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// The number name of the channel as a C string
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `DEVICE_OUTPUT_ELEMENT_NUMBER_NAME` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_NUMBER_NAME_C_STRING: Property<
    String,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNumberName,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_c_string,
    encode_c_string,
);

/// Whether the device can mix audio from several processes
///
/// `false` means all I/O is done in each stream's physical format
///
/// Deprecated by CoreAudio: the stream's format flags say whether it mixes
pub const DEVICE_SUPPORTS_MIXING: Property<bool, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioDevicePropertySupportsMixing,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The format of the stream containing the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `STREAM_VIRTUAL_FORMAT` instead
///
/// Input scoped
pub const DEVICE_INPUT_STREAM_FORMAT: Property<
    StreamDescription,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormat,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The format of the stream containing the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `STREAM_VIRTUAL_FORMAT` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_STREAM_FORMAT: Property<
    StreamDescription,
    Device,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormat,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The formats available to the stream containing the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_VIRTUAL_FORMATS` instead
///
/// Input scoped
pub const DEVICE_INPUT_STREAM_FORMATS: Property<
    Vec<StreamDescription>,
    Device,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormats,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_vec_stream_description,
    encode_vec_stream_description,
);

/// The formats available to the stream containing the channel
///
/// Provide the channel as the element
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_VIRTUAL_FORMATS` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_STREAM_FORMATS: Property<
    Vec<StreamDescription>,
    Device,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormats,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_vec_stream_description,
    encode_vec_stream_description,
);

/// Checks whether the stream containing the channel supports a format
///
/// Provide the channel as the element
/// Use with `translate`, passing the format to check
/// Fields set to `0` are ignored, and an unsupported format returns an error
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_VIRTUAL_FORMATS` instead
///
/// Input scoped
pub const DEVICE_INPUT_STREAM_FORMAT_SUPPORTED: Property<
    StreamDescription,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormatSupported,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// Checks whether the stream containing the channel supports a format
///
/// Provide the channel as the element
/// Use with `translate`, passing the format to check
/// Fields set to `0` are ignored, and an unsupported format returns an error
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_VIRTUAL_FORMATS` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_STREAM_FORMAT_SUPPORTED: Property<
    StreamDescription,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormatSupported,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The closest format the stream containing the channel has to another
///
/// Provide the channel as the element
/// Use with `translate`, passing the format to match
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_VIRTUAL_FORMATS` instead
///
/// Input scoped
pub const DEVICE_INPUT_STREAM_FORMAT_MATCH: Property<
    StreamDescription,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormatMatch,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The closest format the stream containing the channel has to another
///
/// Provide the channel as the element
/// Use with `translate`, passing the format to match
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_VIRTUAL_FORMATS` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_STREAM_FORMAT_MATCH: Property<
    StreamDescription,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyStreamFormatMatch,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The name of a data source as a C string, looked up by its ID
///
/// Provide the channel as the element
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_INPUT_DATA_SOURCE_NAME` instead
///
/// Input scoped
pub const DEVICE_INPUT_DATA_SOURCE_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceNameForID,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a data source as a C string, looked up by its ID
///
/// Provide the channel as the element
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_OUTPUT_DATA_SOURCE_NAME` instead
///
/// Output scoped
pub const DEVICE_OUTPUT_DATA_SOURCE_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyDataSourceNameForID,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a clock source as a C string, looked up by its ID
///
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_CLOCK_SOURCE_NAME` instead
pub const DEVICE_CLOCK_SOURCE_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyClockSourceNameForID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a play-through destination as a C string, looked up by its ID
///
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_PLAY_THRU_DESTINATION_NAME` instead
pub const DEVICE_PLAY_THRU_DESTINATION_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioDevicePropertyPlayThruDestinationNameForID,
        kAudioObjectPropertyScopePlayThrough,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a nominal line level as a C string, looked up by its ID
///
/// Provide the channel as the element
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME`
/// instead
///
/// Input scoped
pub const DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevelNameForID,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a nominal line level as a C string, looked up by its ID
///
/// Provide the channel as the element
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME`
/// instead
///
/// Output scoped
pub const DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyChannelNominalLineLevelNameForID,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a high pass filter setting as a C string, looked up by its ID
///
/// Provide the channel as the element
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME`
/// instead
///
/// Input scoped
pub const DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettingNameForID,
        kAudioObjectPropertyScopeInput,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

/// The name of a high pass filter setting as a C string, looked up by its ID
///
/// Provide the channel as the element
/// Use with `translate`, passing the ID
///
/// Deprecated by CoreAudio: use `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME`
/// instead
///
/// Output scoped
pub const DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME_C_STRING: Property<
    ValueTranslation<u32, String>,
    Device,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioDevicePropertyHighPassFilterSettingNameForID,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_id_to_c_string_translation,
    encode_id_to_c_string_translation,
);

// ---- Aggregate device constants ----
// Properties of aggregate devices, such as `DeviceAggregateDevice`

/// The UIDs of every device in the aggregate, whether present or not, in
/// channel order
///
/// Write a new list to change which devices the aggregate combines
pub const AGGREGATE_FULL_SUB_DEVICE_LIST: Property<
    Vec<String>,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioAggregateDevicePropertyFullSubDeviceList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_string,
    encode_vec_string,
);

/// The `AudioObjectID`s of the devices in the aggregate that are currently
/// present
pub const AGGREGATE_ACTIVE_SUB_DEVICE_LIST: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioAggregateDevicePropertyActiveSubDeviceList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The UID of the device the aggregate takes its clock from
///
/// Every other device is drift corrected to it
/// Write a sub-device's UID to change it
pub const AGGREGATE_MAIN_SUB_DEVICE: Property<String, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioAggregateDevicePropertyMainSubDevice,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The UID of the clock device serving as the aggregate's time base
///
/// When set, it overrides `AGGREGATE_MAIN_SUB_DEVICE` as the clock and every
/// sub-device is drift corrected to it
pub const AGGREGATE_CLOCK_DEVICE: Property<String, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioAggregateDevicePropertyClockDevice,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// The UIDs of the process taps in the aggregate
///
/// Write a new list to change which taps the aggregate reads
pub const AGGREGATE_TAP_LIST: Property<Vec<String>, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioAggregateDevicePropertyTapList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_string,
        encode_vec_string,
    );

/// The `AudioObjectID`s of the sub-tap objects in the aggregate, one per
/// tap that is currently present
pub const AGGREGATE_SUB_TAP_LIST: Property<
    Vec<AudioObjectID>,
    Device,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioAggregateDevicePropertySubTapList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The dictionary describing what the aggregate is made of
///
/// Uses the same keys as creating an aggregate device
pub const AGGREGATE_COMPOSITION: Property<PropertyList, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioAggregateDevicePropertyComposition,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_dictionary,
        encode_dictionary,
    );

// ---- Sub-device constants ----
// Properties of the sub-device objects an aggregate device owns, found by
// filtering `OBJECT_OWNED_OBJECTS` to the class `asub`

/// The number of frames added to the latency compensation of the sub-device
///
/// Negative values subtract from it
pub const SUB_DEVICE_EXTRA_LATENCY: Property<f64, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioSubDevicePropertyExtraLatency,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

/// Whether the sub-device is drift corrected to the aggregate's clock
pub const SUB_DEVICE_DRIFT_COMPENSATION: Property<bool, Device, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioSubDevicePropertyDriftCompensation,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The quality of the drift correction, from `0` to `128`
///
/// Higher values sound better and use more CPU
pub const SUB_DEVICE_DRIFT_COMPENSATION_QUALITY: Property<
    u32,
    Device,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioSubDevicePropertyDriftCompensationQuality,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

// ---- Sub-tap constants ----
// Properties of the taps inside an aggregate device, listed by
// `AGGREGATE_SUB_TAP_LIST`

/// The number of frames added to the latency compensation of the sub-tap
///
/// Negative values subtract from it
pub const SUB_TAP_EXTRA_LATENCY: Property<f64, SubTap, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioSubTapPropertyExtraLatency,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

/// Whether the sub-tap is drift corrected to the aggregate's clock
pub const SUB_TAP_DRIFT_COMPENSATION: Property<bool, SubTap, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioSubTapPropertyDriftCompensation,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The quality of the drift correction, from `0` to `128`
///
/// Higher values sound better and use more CPU
pub const SUB_TAP_DRIFT_COMPENSATION_QUALITY: Property<
    u32,
    SubTap,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioSubTapPropertyDriftCompensationQuality,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

// ---- End point device constants ----
// Properties of end point devices, which a transport manager creates

/// The `AudioObjectID`s of the end points in an end point device
pub const END_POINT_LIST: Property<Vec<AudioObjectID>, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioEndPointDevicePropertyEndPointList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The PID of the process that owns an end point device, or `0` if it is
/// public
pub const END_POINT_IS_PRIVATE: Property<i32, Device, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioEndPointDevicePropertyIsPrivate,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<i32>() as u32),
    read_i32,
    encode_i32,
);

/// The dictionary describing what the end point device is made of
pub const END_POINT_COMPOSITION: Property<PropertyList, Device, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioEndPointDevicePropertyComposition,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_dictionary,
        encode_dictionary,
    );

// ---- Stream constants ----

/// The display name of this stream
///
/// Usually reflects the stream's direction and channel layout — for example
/// "Built-in Microphone" or "Headphones"
/// Listen to be notified of name changes
pub const STREAM_NAME: Property<String, Stream, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioObjectPropertyName, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// Whether this stream is currently active and processing audio
///
/// A stream can exist but be inactive — for example when the device is idle or
/// when the stream has been deactivated by the driver
/// Listen to track changes in stream activity
pub const STREAM_IS_ACTIVE: Property<bool, Stream, ReadWrite, Listenable, NoExtra> = Property::new(
    address(
        kAudioStreamPropertyIsActive,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The direction of this stream: `0` for output, `1` for input
///
/// Fixed at stream creation — a stream cannot change direction at runtime
/// Use this to determine whether the stream carries data to or from the
/// hardware without having to track which device scope it came from
pub const STREAM_DIRECTION: Property<Scope, Stream, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioStreamPropertyDirection,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_scope,
    encode_scope,
);

/// The audio format this stream presents to the client application
///
/// This is the format your app sends or receives — sample rate, bit depth,
/// channel count, and encoding
/// The hardware may use a different physical format internally (see
/// `STREAM_PHYSICAL_FORMAT`) and convert
/// Writing this requests a format change; listen to confirm when it takes
/// effect
pub const STREAM_VIRTUAL_FORMAT: Property<
    StreamDescription,
    Stream,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyVirtualFormat,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The audio format the hardware actually uses on this stream
///
/// May differ from `STREAM_VIRTUAL_FORMAT` when the driver performs sample
/// rate conversion or bit-depth expansion
/// Changing the physical format affects the underlying hardware configuration
/// and may impact all clients sharing the device
pub const STREAM_PHYSICAL_FORMAT: Property<
    StreamDescription,
    Stream,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyPhysicalFormat,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// A code describing the physical endpoint this stream connects to
///
/// Matches one of the `kAudioStreamTerminalType*` constants — for example
/// `kAudioStreamTerminalTypeMicrophone`, `kAudioStreamTerminalTypeHeadphones`,
/// or `kAudioStreamTerminalTypeSpeaker`
/// Useful for choosing an appropriate icon or routing hint in UI
pub const TERMINAL_TYPE: Property<TerminalType, Stream, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioStreamPropertyTerminalType,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_terminal_type,
        encode_terminal_type,
    );

/// The one-based device channel number that corresponds to element 1 of this stream
///
/// Used to map stream-relative channel positions to absolute device channel
/// numbers
/// For example, if a stream starts at channel 3, its element 1 is device
/// channel 3, element 2 is device channel 4, and so on
pub const STARTING_CHANNEL: Property<u32, Stream, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioStreamPropertyStartingChannel,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// All virtual formats this stream can present to clients, each paired with a sample rate range
///
/// Use this to populate a format selector for the client-facing audio format
/// Each entry combines a `StreamDescription` with the range of sample rates
/// supported at that format
/// Listen to detect format availability changes
pub const STREAM_AVAILABLE_VIRTUAL_FORMATS: Property<
    Vec<StreamRangedDescription>,
    Stream,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyAvailableVirtualFormats,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_stream_ranged_description,
    encode_vec_stream_ranged_description,
);

/// All physical formats the hardware natively supports, each paired with a sample rate range
///
/// Unlike the virtual formats, these reflect what the hardware DAC or ADC can
/// actually run at
/// Selecting a physical format that matches your target sample rate avoids
/// driver-level sample rate conversion
pub const STREAM_AVAILABLE_PHYSICAL_FORMATS: Property<
    Vec<StreamRangedDescription>,
    Stream,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyAvailablePhysicalFormats,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_stream_ranged_description,
    encode_vec_stream_ranged_description,
);

/// Frames of latency introduced by this stream, in addition to the device latency
///
/// Add this to `DEVICE_INPUT_LATENCY` or `DEVICE_OUTPUT_LATENCY` and the
/// buffer size for the total hardware latency on this audio path
/// Listen to detect latency changes when the format or clock changes
pub const STREAM_LATENCY: Property<u32, Stream, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioStreamPropertyLatency, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The physical formats available to the stream
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_PHYSICAL_FORMATS` instead
pub const STREAM_PHYSICAL_FORMATS: Property<
    Vec<StreamDescription>,
    Stream,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyPhysicalFormats,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_stream_description,
    encode_vec_stream_description,
);

/// Checks whether the stream supports a physical format
///
/// Use with `translate`, passing the format to check
/// Fields set to `0` are ignored, and an unsupported format returns an error
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_PHYSICAL_FORMATS` instead
pub const STREAM_PHYSICAL_FORMAT_SUPPORTED: Property<
    StreamDescription,
    Stream,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyPhysicalFormatSupported,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

/// The closest physical format the stream has to another
///
/// Use with `translate`, passing the format to match
///
/// Deprecated by CoreAudio: use `STREAM_AVAILABLE_PHYSICAL_FORMATS` instead
pub const STREAM_PHYSICAL_FORMAT_MATCH: Property<
    StreamDescription,
    Stream,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioStreamPropertyPhysicalFormatMatch,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

// ---- System constants ----

/// The name of the HAL system object — always "HAL"
pub const SYSTEM_NAME: Property<String, System, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioObjectPropertyName, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The `AudioObjectID`s of all audio devices currently known to the HAL
///
/// Includes built-in and all connected external hardware
/// Listen to detect devices being plugged in or removed — the list changes on
/// any connect/disconnect event
pub const SYSTEM_DEVICES: Property<Vec<AudioObjectID>, System, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyDevices,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The `AudioObjectID` of the device currently selected as the system default input
///
/// Write a device's ID to change the system default input
/// Listen to detect when the user or another process changes it — for example
/// via System Settings or the menu bar volume control
pub const SYSTEM_DEFAULT_INPUT: Property<AudioObjectID, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyDefaultInputDevice,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_audio_object_id,
        encode_audio_object_id,
    );

/// The `AudioObjectID` of the device currently selected as the system default output
///
/// Write a device's ID to change the system default output
/// Listen to detect when the user or another process changes it
pub const SYSTEM_DEFAULT_OUTPUT: Property<AudioObjectID, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyDefaultOutputDevice,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<AudioObjectID>() as u32),
        read_audio_object_id,
        encode_audio_object_id,
    );

/// The `AudioObjectID`s of all audio box objects known to the HAL
///
/// Boxes represent external hardware enclosures and may contain one or more
/// devices
/// Listen to detect boxes being connected or disconnected
pub const SYSTEM_BOX_LIST: Property<Vec<AudioObjectID>, System, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyBoxList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The `AudioObjectID`s of all standalone clock devices known to the HAL
///
/// Clock devices are dedicated word-clock or sync sources that carry timing
/// but no audio
/// Listen to detect clock devices being connected or removed
pub const SYSTEM_CLOCK_DEVICE_LIST: Property<
    Vec<AudioObjectID>,
    System,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyClockDeviceList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// Whether the HAL daemon is currently starting up or shutting down
///
/// Attempting to use audio during this window may fail
/// Check this if your app initialises audio at launch and needs to handle the
/// case where the HAL is not yet ready
pub const SYSTEM_IS_INITING_OR_EXITING: Property<bool, System, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyIsInitingOrExiting,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the HAL will allow the system to sleep while audio I/O is active
///
/// Write `false` to hold a sleep assertion during low-latency recording or
/// playback
/// Remember to restore it to `true` when audio stops, or the system will never
/// sleep while your process is running
pub const SYSTEM_SLEEPING_IS_ALLOWED: Property<bool, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertySleepingIsAllowed,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The `AudioObjectID`s of all HAL plug-ins currently loaded
///
/// Plug-ins provide the driver layer between the HAL and hardware
/// Listen to detect plug-ins being loaded or unloaded, which typically happens
/// when a third-party audio device's driver is installed or removed
pub const SYSTEM_PLUGIN_LIST: Property<Vec<AudioObjectID>, System, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyPlugInList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// A hint to the HAL about the system's current power mode
///
/// Writing `kAudioHardwarePowerHintFavorSavingPower` allows the HAL to make
/// power-optimised scheduling decisions
/// Writing `kAudioHardwarePowerHintNone` restores normal behaviour
pub const SYSTEM_POWER_HINT: Property<PowerHint, System, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyPowerHint,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_power_hint,
        encode_power_hint,
    );

/// The `AudioObjectID`s of all audio tap objects currently known to the HAL
///
/// Taps intercept audio streams for monitoring, recording, or processing
/// without requiring exclusive device access
/// Listen to detect taps being created or destroyed
pub const SYSTEM_TAP_LIST: Property<Vec<AudioObjectID>, System, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyTapList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The `AudioObjectID` of the device used for system alert and UI sounds
///
/// May be different from the default output device
/// Write a device's ID to redirect system sounds to a specific output
/// Listen to detect when the user changes it in System Settings
pub const SYSTEM_DEFAULT_SYSTEM_OUTPUT: Property<
    AudioObjectID,
    System,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyDefaultSystemOutputDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a device UID string to the `AudioObjectID` of the matching device
///
/// Provide the UID string as the qualifier
/// Returns `kAudioObjectUnknown` if no currently connected device has that UID
/// Use this to restore a saved device reference across sessions
pub const SYSTEM_TRANSLATE_UID_TO_DEVICE: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslateUIDToDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a box UID string to the `AudioObjectID` of the matching box
///
/// Provide the UID string as the qualifier
/// Returns `kAudioObjectUnknown` if no connected box has that UID
pub const SYSTEM_TRANSLATE_UID_TO_BOX: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslateUIDToBox,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a clock device UID string to the `AudioObjectID` of the matching clock device
///
/// Provide the UID string as the qualifier
/// Returns `kAudioObjectUnknown` if no connected clock device has that UID
pub const SYSTEM_TRANSLATE_UID_TO_CLOCK_DEVICE: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslateUIDToClockDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a HAL plug-in bundle ID to the `AudioObjectID` of the loaded plug-in
///
/// Provide the bundle ID string as the qualifier
/// Returns `kAudioObjectUnknown` if no plug-in with that bundle ID is currently
/// loaded
pub const SYSTEM_TRANSLATE_BUNDLE_ID_TO_PLUGIN: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslateBundleIDToPlugIn,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a transport manager bundle ID to the `AudioObjectID` of the matching manager
///
/// Provide the bundle ID string as the qualifier
/// Returns `kAudioObjectUnknown` if no transport manager with that bundle ID is
/// currently loaded
pub const SYSTEM_TRANSLATE_BUNDLE_ID_TO_TRANSPORT_MANAGER: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslateBundleIDToTransportManager,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a tap UID string to the `AudioObjectID` of the matching tap
///
/// Provide the UID string as the qualifier
/// Returns `kAudioObjectUnknown` if no tap has that UID
pub const SYSTEM_TRANSLATE_UID_TO_TAP: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslateUIDToTap,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Translates a PID to the `AudioObjectID` of that process's process object
///
/// Provide the PID (`i32`) as the qualifier
/// Returns `kAudioObjectUnknown` if the process hasn't used CoreAudio
pub const SYSTEM_TRANSLATE_PID_TO_PROCESS: Property<
    AudioObjectID,
    System,
    ReadOnly,
    Silent,
    NeedQualifier<i32>,
> = Property::new(
    address(
        kAudioHardwarePropertyTranslatePIDToProcessObject,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// The `AudioObjectID`s of all transport manager objects known to the HAL
///
/// Transport managers handle discovery and configuration of audio devices over
/// a particular protocol — for example, the AVB or Thunderbolt transport
/// managers
pub const SYSTEM_TRANSPORT_MANAGER_LIST: Property<
    Vec<AudioObjectID>,
    System,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyTransportManagerList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// Whether the HAL is currently downmixing stereo output to mono
///
/// Useful for accessibility scenarios or devices with a single speaker
/// Note that this is a global system setting and affects all audio output, not
/// just your process
pub const SYSTEM_MIX_STEREO_TO_MONO: Property<bool, System, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyMixStereoToMono,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether this process contains the main instance of the HAL
///
/// Plug-ins only save and restore their devices' settings in the main instance
pub const SYSTEM_PROCESS_IS_MAIN: Property<bool, System, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioHardwarePropertyProcessIsMain,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Write-only property that broadcasts a user-identity-changed notification system-wide
///
/// Writing any value signals to all HAL clients that the current user has
/// changed — for example after fast-user switching — allowing them to refresh
/// any user-specific audio state
/// Listen to receive these notifications from other processes
pub const SYSTEM_USER_ID_CHANGED: Property<u32, System, WriteOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyUserIDChanged,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_write_only,
        encode_u32,
    );

/// Whether audio from this process is currently audible at the system level
///
/// `false` means this process is muted system-wide, independently of any
/// per-device volume or mute settings
/// Another process (or the system itself) can mute this process
/// Listen to detect when the system mutes or unmutes your process
pub const SYSTEM_PROCESS_IS_AUDIBLE: Property<bool, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyProcessIsAudible,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether this process's input is silenced on every device
///
/// While `true`, the input this process reads is all zeros, though the
/// devices keep running
pub const SYSTEM_PROCESS_INPUT_MUTE: Property<bool, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyProcessInputMute,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the HAL daemon may unload itself when the last client disconnects
///
/// Write `false` if your process needs the HAL to persist between I/O sessions
/// — for example to preserve listener registrations or shared state
/// Restore to `true` when no longer needed
pub const SYSTEM_UNLOADING_IS_ALLOWED: Property<bool, System, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyUnloadingIsAllowed,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether any process is allowed to take exclusive (hog mode) access to a device
///
/// Write `false` to prevent any process from claiming hog mode system-wide —
/// useful in environments where shared audio access must be enforced
/// Note that this requires appropriate privileges to set
pub const SYSTEM_HOG_MODE_IS_ALLOWED: Property<bool, System, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyHogModeIsAllowed,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether this process's user session is currently active, or the system is headless
///
/// `false` during fast-user switching when another user's session is in the
/// foreground
/// Listen to pause or resume audio when your session moves in or out of the
/// foreground — playing audio in a background session is typically disallowed
/// or undesirable
pub const SYSTEM_USER_SESSION_IS_ACTIVE_OR_HEADLESS: Property<
    bool,
    System,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyUserSessionIsActiveOrHeadless,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Notification property that fires whenever the HAL daemon restarts
///
/// The value carries no meaning
/// Listen to this property to detect daemon restarts and re-initialise any HAL
/// state that does not survive a restart — such as IOProcs, listeners, and hog
/// mode claims
pub const SYSTEM_SERVICE_RESTARTED: Property<u32, System, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyServiceRestarted,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// Whether this process contains the main instance of the HAL
///
/// Reads the older `mast` selector
///
/// Deprecated by CoreAudio: use `SYSTEM_PROCESS_IS_MAIN` instead
#[allow(deprecated)]
pub const SYSTEM_PROCESS_IS_MASTER: Property<bool, System, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyProcessIsMaster,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The run loop the HAL delivers its notifications on
///
/// `None` is a thread of the HAL's own
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_RUN_LOOP: Property<Option<RunLoop>, System, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyRunLoop,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_run_loop,
        encode_run_loop,
    );

/// Finds a device by its UID
///
/// Use with `translate`, passing the UID
/// The ID is `0` when no device matches
///
/// Deprecated by CoreAudio: use `SYSTEM_TRANSLATE_UID_TO_DEVICE` instead
pub const SYSTEM_DEVICE_FOR_UID: Property<
    ValueTranslation<String, AudioObjectID>,
    System,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyDeviceForUID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string_to_id_translation,
    encode_string_to_id_translation,
);

/// Finds a plug-in by its bundle ID
///
/// Use with `translate`, passing the bundle ID
/// The ID is `0` when no plug-in matches
///
/// Deprecated by CoreAudio: use `SYSTEM_TRANSLATE_BUNDLE_ID_TO_PLUGIN` instead
pub const SYSTEM_PLUGIN_FOR_BUNDLE_ID: Property<
    ValueTranslation<String, AudioObjectID>,
    System,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyPlugInForBundleID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string_to_id_translation,
    encode_string_to_id_translation,
);

/// The volume of the boot chime, from `0.0` to `1.0`
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_BOOT_CHIME_VOLUME_SCALAR: Property<f32, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyBootChimeVolumeScalar,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The volume of the boot chime in dB
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_BOOT_CHIME_VOLUME_DECIBELS: Property<f32, System, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioHardwarePropertyBootChimeVolumeDecibels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The dB range of the boot chime's volume
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_BOOT_CHIME_VOLUME_RANGE_DECIBELS: Property<
    DBRange,
    System,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyBootChimeVolumeRangeDecibels,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioValueRange>() as u32),
    read_db_range,
    encode_db_range,
);

/// Converts a boot chime volume scalar to dB
///
/// Use with `translate`, passing the scalar to convert
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_BOOT_CHIME_VOLUME_SCALAR_TO_DECIBELS: Property<
    f32,
    System,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyBootChimeVolumeScalarToDecibels,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// Converts a boot chime volume in dB to a scalar
///
/// Use with `translate`, passing the dB value to convert
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_BOOT_CHIME_VOLUME_DECIBELS_TO_SCALAR: Property<
    f32,
    System,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyBootChimeVolumeDecibelsToScalar,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<f32>() as u32),
    read_f32,
    encode_f32,
);

/// The curve the HAL uses to convert between dB and scalar boot chime volumes
///
/// Deprecated by CoreAudio, with no replacement
pub const SYSTEM_BOOT_CHIME_VOLUME_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    System,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyBootChimeVolumeDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

// ---- Process constants ----
// Every process that has used CoreAudio has a process object (macOS 14.2+),
// listed by `SYSTEM_PROCESS_OBJECT_LIST`

/// The `AudioObjectID` of every process object: each process that has used
/// CoreAudio (macOS 14.2+)
///
/// Listen to hear processes come and go
/// Wrap the IDs with
/// [`AudioObject::<System>::processes`](crate::AudioObject::processes)
pub const SYSTEM_PROCESS_OBJECT_LIST: Property<
    Vec<AudioObjectID>,
    System,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioHardwarePropertyProcessObjectList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The PID of the process
pub const PROCESS_PID: Property<i32, Process, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioProcessPropertyPID, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<i32>() as u32),
    read_i32,
    encode_i32,
);

/// The bundle ID of the process
///
/// Empty for a process that isn't in a bundle, such as a command-line tool
pub const PROCESS_BUNDLE_ID: Property<String, Process, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioProcessPropertyBundleID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// Whether the process is running audio input or output on any device
pub const PROCESS_IS_RUNNING: Property<bool, Process, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioProcessPropertyIsRunning,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the process is running audio input on any device
pub const PROCESS_IS_RUNNING_INPUT: Property<bool, Process, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioProcessPropertyIsRunningInput,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// Whether the process is running audio output on any device
pub const PROCESS_IS_RUNNING_OUTPUT: Property<bool, Process, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioProcessPropertyIsRunningOutput,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The `AudioObjectID`s of the devices the process is playing to
pub const PROCESS_OUTPUT_DEVICES: Property<
    Vec<AudioObjectID>,
    Process,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioProcessPropertyDevices,
        kAudioObjectPropertyScopeOutput,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The `AudioObjectID`s of the devices the process is recording from
pub const PROCESS_INPUT_DEVICES: Property<
    Vec<AudioObjectID>,
    Process,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(kAudioProcessPropertyDevices, kAudioObjectPropertyScopeInput),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

// ---- Tap constants ----

/// The tap's UID: what an aggregate device's tap list refers to it by
pub const TAP_UID: Property<String, Tap, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioTapPropertyUID, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The format of the audio the tap delivers
pub const TAP_FORMAT: Property<StreamDescription, Tap, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioTapPropertyFormat, kAudioObjectPropertyScopeGlobal),
        PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
        read_stream_description,
        encode_stream_description,
    );

/// The description the tap was created from
///
/// Write a new one to change what an existing tap captures
///
/// Needs the `process-tap` feature
#[cfg(feature = "process-tap")]
pub const TAP_DESCRIPTION: Property<TapDescription, Tap, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioTapPropertyDescription,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_tap_description,
        encode_tap_description,
    );

// ---- Box constants ----
// Properties of audio boxes, listed by `SYSTEM_BOX_LIST`

/// The UID of the box
///
/// Stays the same across reboots
pub const BOX_UID: Property<String, AudioBox, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioBoxPropertyBoxUID, kAudioObjectPropertyScopeGlobal),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// How the box is connected to the system
pub const BOX_TRANSPORT_TYPE: Property<TransportType, AudioBox, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioBoxPropertyTransportType,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_transport_type,
        encode_transport_type,
    );

/// Whether the box supports audio
pub const BOX_HAS_AUDIO: Property<bool, AudioBox, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioBoxPropertyHasAudio, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the box supports video
pub const BOX_HAS_VIDEO: Property<bool, AudioBox, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioBoxPropertyHasVideo, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the box supports MIDI
pub const BOX_HAS_MIDI: Property<bool, AudioBox, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioBoxPropertyHasMIDI, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the box needs authentication before it can be used
pub const BOX_IS_PROTECTED: Property<bool, AudioBox, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioBoxPropertyIsProtected,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the contents of the box are available to the system
///
/// Write `true` to acquire the box and `false` to release it
/// Some boxes don't allow writing
pub const BOX_ACQUIRED: Property<bool, AudioBox, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioBoxPropertyAcquired, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The `OSStatus` explaining why acquiring the box failed
///
/// Mostly useful to listen to
pub const BOX_ACQUISITION_FAILED: Property<i32, AudioBox, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioBoxPropertyAcquisitionFailed,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<i32>() as u32),
        read_i32,
        encode_i32,
    );

/// The `AudioObjectID`s of the devices that came from the box
///
/// Empty until the box is acquired
pub const BOX_DEVICE_LIST: Property<Vec<AudioObjectID>, AudioBox, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioBoxPropertyDeviceList, kAudioObjectPropertyScopeGlobal),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The `AudioObjectID`s of the clock devices that came from the box
///
/// Empty until the box is acquired
pub const BOX_CLOCK_DEVICE_LIST: Property<
    Vec<AudioObjectID>,
    AudioBox,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioBoxPropertyClockDeviceList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

// ---- Clock device constants ----
// Properties of clock devices, listed by `SYSTEM_CLOCK_DEVICE_LIST`

/// The UID of the clock device
///
/// Stays the same across reboots
pub const CLOCK_UID: Property<String, Clock, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioClockDevicePropertyDeviceUID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// How the clock device is connected to the system
pub const CLOCK_TRANSPORT_TYPE: Property<TransportType, Clock, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioClockDevicePropertyTransportType,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_transport_type,
        encode_transport_type,
    );

/// The clock domain the clock device belongs to
///
/// Devices sharing a domain can be synchronised in hardware
/// `0` means the domain is unknown, and never matches another device
pub const CLOCK_DOMAIN: Property<u32, Clock, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioClockDevicePropertyClockDomain,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// Whether the clock device is ready and available
pub const CLOCK_IS_ALIVE: Property<bool, Clock, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioClockDevicePropertyDeviceIsAlive,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// Whether the clock device is providing times
///
/// Notifications usually arrive on the clock device's I/O thread
pub const CLOCK_IS_RUNNING: Property<bool, Clock, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioClockDevicePropertyDeviceIsRunning,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

/// The latency of the clock device in frames
pub const CLOCK_LATENCY: Property<u32, Clock, ReadOnly, Listenable, NoExtra> = Property::new(
    address(
        kAudioClockDevicePropertyLatency,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The `AudioObjectID`s of the controls on the clock device
///
/// Listen to know when control IDs you have kept are no longer valid
pub const CLOCK_CONTROL_LIST: Property<Vec<AudioObjectID>, Clock, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioClockDevicePropertyControlList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// The nominal sample rate of the clock device
pub const CLOCK_NOMINAL_SAMPLE_RATE: Property<f64, Clock, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioClockDevicePropertyNominalSampleRate,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

/// The nominal sample rates the clock device supports
pub const CLOCK_AVAILABLE_SAMPLE_RATES: Property<
    Vec<SampleRateRange>,
    Clock,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioClockDevicePropertyAvailableNominalSampleRates,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_sample_rate_range,
    encode_vec_sample_rate_range,
);

// ---- Plug-in constants ----
// Properties of HAL plug-ins, listed by `SYSTEM_PLUGIN_LIST`

/// The bundle ID of the plug-in
pub const PLUGIN_BUNDLE_ID: Property<String, Plugin, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioPlugInPropertyBundleID,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The `AudioObjectID`s of the devices the plug-in provides
pub const PLUGIN_DEVICE_LIST: Property<Vec<AudioObjectID>, Plugin, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioPlugInPropertyDeviceList,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// Finds one of the plug-in's devices by its UID
///
/// Provide the UID as the qualifier
/// The ID is `0` when nothing matches
pub const PLUGIN_TRANSLATE_UID_TO_DEVICE: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioPlugInPropertyTranslateUIDToDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// The `AudioObjectID`s of the boxes the plug-in provides
pub const PLUGIN_BOX_LIST: Property<Vec<AudioObjectID>, Plugin, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioPlugInPropertyBoxList, kAudioObjectPropertyScopeGlobal),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

/// Finds one of the plug-in's boxes by its UID
///
/// Provide the UID as the qualifier
/// The ID is `0` when nothing matches
pub const PLUGIN_TRANSLATE_UID_TO_BOX: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioPlugInPropertyTranslateUIDToBox,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// The `AudioObjectID`s of the clock devices the plug-in provides
pub const PLUGIN_CLOCK_DEVICE_LIST: Property<
    Vec<AudioObjectID>,
    Plugin,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioPlugInPropertyClockDeviceList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// Finds one of the plug-in's clock devices by its UID
///
/// Provide the UID as the qualifier
/// The ID is `0` when nothing matches
pub const PLUGIN_TRANSLATE_UID_TO_CLOCK_DEVICE: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioPlugInPropertyTranslateUIDToClockDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// The path of the plug-in's resource bundle
///
/// Relative to the plug-in's own bundle
pub const PLUGIN_RESOURCE_BUNDLE: Property<String, Plugin, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioPlugInPropertyResourceBundle,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

/// Creates an aggregate device and returns its `AudioObjectID`
///
/// Reading this is what creates the device
/// Provide the dictionary describing the aggregate as the qualifier
pub const PLUGIN_CREATE_AGGREGATE_DEVICE: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NeedQualifier<PropertyList>,
> = Property::new(
    address(
        kAudioPlugInCreateAggregateDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Destroys an aggregate device
///
/// Use with `translate`, passing the `AudioObjectID` of the aggregate
/// The device may outlive the call by a moment
pub const PLUGIN_DESTROY_AGGREGATE_DEVICE: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioPlugInDestroyAggregateDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

// ---- Transport manager constants ----
// Properties of transport managers, which are plug-ins that create end point
// devices, listed by `SYSTEM_TRANSPORT_MANAGER_LIST`

/// The `AudioObjectID`s of the end points the transport manager provides
pub const TRANSPORT_MANAGER_END_POINT_LIST: Property<
    Vec<AudioObjectID>,
    Plugin,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioTransportManagerPropertyEndPointList,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// Finds one of the transport manager's end points by its UID
///
/// Provide the UID as the qualifier
/// The ID is `0` when nothing matches
pub const TRANSPORT_MANAGER_TRANSLATE_UID_TO_END_POINT: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NeedQualifier<String>,
> = Property::new(
    address(
        kAudioTransportManagerPropertyTranslateUIDToEndPoint,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// The kind of connection the transport manager handles
pub const TRANSPORT_MANAGER_TRANSPORT_TYPE: Property<
    TransportType,
    Plugin,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioTransportManagerPropertyTransportType,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_transport_type,
    encode_transport_type,
);

/// Creates an end point device and returns its `AudioObjectID`
///
/// Reading this is what creates the device
/// Provide the dictionary describing the device as the qualifier
pub const TRANSPORT_MANAGER_CREATE_END_POINT_DEVICE: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NeedQualifier<PropertyList>,
> = Property::new(
    address(
        kAudioTransportManagerCreateEndPointDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

/// Destroys an end point device
///
/// Use with `translate`, passing the `AudioObjectID` of the device
pub const TRANSPORT_MANAGER_DESTROY_END_POINT_DEVICE: Property<
    AudioObjectID,
    Plugin,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioTransportManagerDestroyEndPointDevice,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

// ---- Control constants ----
// Properties of control objects, listed by `DEVICE_CONTROL_LIST`
// `OBJECT_CLASS` says which kind a control is

/// The scope of the owning device that the control applies to
///
/// Play-through controls use a scope that `Scope` doesn't have yet
pub const CONTROL_SCOPE: Property<Scope, Control, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioControlPropertyScope, kAudioObjectPropertyScopeGlobal),
    PropertySize::Known(size_of::<u32>() as u32),
    read_property_scope,
    encode_property_scope,
);

/// The element of the owning device that the control applies to
pub const CONTROL_ELEMENT: Property<u32, Control, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioControlPropertyElement,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// Tells apart controls of the same class that control different things
///
/// Deprecated by CoreAudio, with no replacement
pub const CONTROL_VARIANT: Property<u32, Control, ReadOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioControlPropertyVariant,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

/// The value of a slider control
///
/// Some sliders don't allow writing
pub const SLIDER_CONTROL_VALUE: Property<u32, Control, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioSliderControlPropertyValue,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The smallest and largest value a slider control can take
pub const SLIDER_CONTROL_RANGE: Property<SliderRange, Control, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioSliderControlPropertyRange,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_slider_range,
        encode_slider_range,
    );

/// The value of a level control, from `0.0` to `1.0`
///
/// Writing picks the closest value the hardware has
pub const LEVEL_CONTROL_SCALAR: Property<f32, Control, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioLevelControlPropertyScalarValue,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The value of a level control in dB
///
/// Writing picks the closest value the hardware has
pub const LEVEL_CONTROL_DECIBELS: Property<f32, Control, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioLevelControlPropertyDecibelValue,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The dB range of a level control
pub const LEVEL_CONTROL_RANGE_DECIBELS: Property<DBRange, Control, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioLevelControlPropertyDecibelRange,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<AudioValueRange>() as u32),
        read_db_range,
        encode_db_range,
    );

/// Converts a scalar to dB for a level control
///
/// Use with `translate`, passing the scalar to convert
pub const LEVEL_CONTROL_SCALAR_TO_DECIBELS: Property<f32, Control, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioLevelControlPropertyConvertScalarToDecibels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// Converts dB to a scalar for a level control
///
/// Use with `translate`, passing the dB value to convert
pub const LEVEL_CONTROL_DECIBELS_TO_SCALAR: Property<f32, Control, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioLevelControlPropertyConvertDecibelsToScalar,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The curve a level control uses to convert between dB and scalar values
///
/// Deprecated by CoreAudio, with no replacement
pub const LEVEL_CONTROL_TRANSFER_FUNCTION: Property<
    VolumeTransferFunction,
    Control,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioLevelControlPropertyDecibelsToScalarTransferFunction,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_volume_transfer_function,
    encode_volume_transfer_function,
);

/// Whether a boolean control, such as a mute, is on
///
/// Some controls don't allow writing
pub const BOOLEAN_CONTROL_VALUE: Property<bool, Control, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioBooleanControlPropertyValue,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

/// The IDs of the items currently selected
///
/// Some controls don't allow writing
pub const SELECTOR_CONTROL_CURRENT_ITEM: Property<
    Vec<u32>,
    Control,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioSelectorControlPropertyCurrentItem,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The IDs of every item that can be selected
pub const SELECTOR_CONTROL_AVAILABLE_ITEMS: Property<
    Vec<u32>,
    Control,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioSelectorControlPropertyAvailableItems,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_vec_audio_object_id,
    encode_vec_u32,
);

/// The name of an item
///
/// Provide the item ID as the qualifier
pub const SELECTOR_CONTROL_ITEM_NAME: Property<
    String,
    Control,
    ReadOnly,
    Silent,
    NeedQualifier<u32>,
> = Property::new(
    address(
        kAudioSelectorControlPropertyItemName,
        kAudioObjectPropertyScopeGlobal,
    ),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

/// The kind of an item, whose meaning depends on the control
///
/// Provide the item ID as the qualifier
/// Not every control has it
pub const SELECTOR_CONTROL_ITEM_KIND: Property<u32, Control, ReadOnly, Silent, NeedQualifier<u32>> =
    Property::new(
        address(
            kAudioSelectorControlPropertyItemKind,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

/// The position of a stereo pan control, from `0.0` (left) to `1.0` (right)
pub const STEREO_PAN_CONTROL_VALUE: Property<f32, Control, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioStereoPanControlPropertyValue,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Known(size_of::<f32>() as u32),
        read_f32,
        encode_f32,
    );

/// The two channels a stereo pan control pans between
pub const STEREO_PAN_CONTROL_CHANNELS: Property<ChannelPair, Control, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioStereoPanControlPropertyPanningChannels,
            kAudioObjectPropertyScopeGlobal,
        ),
        PropertySize::Unknown,
        read_channel_pair,
        encode_channel_pair,
    );

// ---- Audio unit constants ----
// Properties of audio units, from `AudioUnitProperties.h`
// An audio unit is an `AudioUnit` handle instead of an `AudioObjectID`, so these
// are read and written with `AudioUnitGetProperty` and `AudioUnitSetProperty`

#[cfg(feature = "audio-units")]
/// The complete state of the audio unit as a preset dictionary
///
/// Save it to keep the unit's settings, and write it back to restore them
pub const UNIT_CLASS_INFO: Property<PropertyList, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_dictionary,
        encode_dictionary,
    );

#[cfg(feature = "audio-units")]
/// The complete state of the audio unit as a preset dictionary
///
/// Provide the part as the element
/// Save it to keep the unit's settings, and write it back to restore them
///
/// Part scoped
pub const UNIT_PART_CLASS_INFO: Property<PropertyList, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_ClassInfo, kAudioUnitScope_Part),
        PropertySize::Unknown,
        read_dictionary,
        encode_dictionary,
    );

#[cfg(feature = "audio-units")]
/// Connects the output of another audio unit to this one
///
/// Provide the bus as the element
/// Write-only
///
/// Input scoped
pub const UNIT_INPUT_MAKE_CONNECTION: Property<
    UnitConnection,
    Unit,
    WriteOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_MakeConnection, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_write_only,
    encode_unit_connection,
);

#[cfg(feature = "audio-units")]
/// The sample rate of the bus
///
/// Provide the bus as the element
///
/// Input scoped
pub const UNIT_INPUT_SAMPLE_RATE: Property<f64, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_SampleRate, kAudioUnitScope_Input),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

#[cfg(feature = "audio-units")]
/// The sample rate of the bus
///
/// Provide the bus as the element
///
/// Output scoped
pub const UNIT_OUTPUT_SAMPLE_RATE: Property<f64, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_SampleRate, kAudioUnitScope_Output),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

#[cfg(feature = "audio-units")]
/// The IDs of the parameters the audio unit has
pub const UNIT_PARAMETER_LIST: Property<Vec<u32>, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ParameterList, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

#[cfg(feature = "audio-units")]
/// The IDs of the parameters the audio unit has
///
/// Provide the bus as the element
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_LIST: Property<Vec<u32>, Unit, ReadOnly, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_ParameterList, kAudioUnitScope_Input),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

#[cfg(feature = "audio-units")]
/// The IDs of the parameters the audio unit has
///
/// Provide the bus as the element
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_LIST: Property<Vec<u32>, Unit, ReadOnly, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_ParameterList, kAudioUnitScope_Output),
        PropertySize::Unknown,
        read_vec_audio_object_id,
        encode_vec_u32,
    );

#[cfg(feature = "audio-units")]
/// The name, unit, range and flags of a parameter
///
/// Provide the parameter ID as the element
pub const UNIT_PARAMETER_INFO: Property<
    UnitParameterInfo,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_ParameterInfo, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_unit_parameter_info,
    encode_unit_parameter_info,
);

#[cfg(feature = "audio-units")]
/// The name, unit, range and flags of a parameter
///
/// Provide the parameter ID as the element
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_INFO: Property<
    UnitParameterInfo,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_ParameterInfo, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_unit_parameter_info,
    encode_unit_parameter_info,
);

#[cfg(feature = "audio-units")]
/// The name, unit, range and flags of a parameter
///
/// Provide the parameter ID as the element
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_INFO: Property<
    UnitParameterInfo,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_ParameterInfo, kAudioUnitScope_Output),
    PropertySize::Unknown,
    read_unit_parameter_info,
    encode_unit_parameter_info,
);

#[cfg(feature = "audio-units")]
/// The function the audio unit uses for one of the audio unit calls
///
/// Provide the call's selector as the element
/// Calling it directly skips the cost of dispatching through the system
pub const UNIT_FAST_DISPATCH: Property<UnitFunctionPointer, Unit, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_FastDispatch, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_unit_function_pointer,
        encode_unit_function_pointer,
    );

#[cfg(feature = "audio-units")]
/// How much of the available render time the audio unit uses, from `0` to `1`
pub const UNIT_CPU_LOAD: Property<f64, Unit, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioUnitProperty_CPULoad, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<f64>() as u32),
    read_f64,
    encode_f64,
);

#[cfg(feature = "audio-units")]
/// The format of the audio on the bus
///
/// Provide the bus as the element
///
/// Input scoped
pub const UNIT_INPUT_STREAM_FORMAT: Property<
    StreamDescription,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

#[cfg(feature = "audio-units")]
/// The format of the audio on the bus
///
/// Provide the bus as the element
///
/// Output scoped
pub const UNIT_OUTPUT_STREAM_FORMAT: Property<
    StreamDescription,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_StreamFormat, kAudioUnitScope_Output),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

#[cfg(feature = "audio-units")]
/// The number of elements, or buses, in the scope
///
/// Only some audio units allow writing it
pub const UNIT_ELEMENT_COUNT: Property<u32, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_ElementCount, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

#[cfg(feature = "audio-units")]
/// The number of elements, or buses, in the scope
///
/// Only some audio units allow writing it
///
/// Input scoped
pub const UNIT_INPUT_ELEMENT_COUNT: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ElementCount, kAudioUnitScope_Input),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The number of elements, or buses, in the scope
///
/// Only some audio units allow writing it
///
/// Output scoped
pub const UNIT_OUTPUT_ELEMENT_COUNT: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ElementCount, kAudioUnitScope_Output),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The time in seconds the audio unit takes to process its input
pub const UNIT_LATENCY: Property<f64, Unit, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_Latency, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<f64>() as u32),
    read_f64,
    encode_f64,
);

#[cfg(feature = "audio-units")]
/// The combinations of input and output channels the audio unit supports
///
/// Negative counts stand for any number of channels
pub const UNIT_SUPPORTED_NUM_CHANNELS: Property<
    Vec<ChannelSupport>,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_SupportedNumChannels,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_channel_support,
    encode_vec_channel_support,
);

#[cfg(feature = "audio-units")]
/// The most frames the audio unit will be asked to render in one call
pub const UNIT_MAXIMUM_FRAMES_PER_SLICE: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_MaximumFramesPerSlice,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// Memory for the audio unit to use when it pulls input from a callback
///
/// Write-only
pub const UNIT_SET_EXTERNAL_BUFFER: Property<UnitExternalBuffer, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_SetExternalBuffer, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_unit_external_buffer,
    );

#[cfg(feature = "audio-units")]
/// The names of each value of an indexed parameter
///
/// Provide the parameter ID as the element
/// There is one name for every value from the minimum to the maximum
pub const UNIT_PARAMETER_VALUE_STRINGS: Property<
    Vec<String>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterValueStrings,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_string,
    encode_vec_string,
);

#[cfg(feature = "audio-units")]
/// The names of each value of an indexed parameter
///
/// Provide the parameter ID as the element
/// There is one name for every value from the minimum to the maximum
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_VALUE_STRINGS: Property<
    Vec<String>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterValueStrings,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_vec_string,
    encode_vec_string,
);

#[cfg(feature = "audio-units")]
/// The names of each value of an indexed parameter
///
/// Provide the parameter ID as the element
/// There is one name for every value from the minimum to the maximum
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_VALUE_STRINGS: Property<
    Vec<String>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterValueStrings,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_vec_string,
    encode_vec_string,
);

#[cfg(feature = "audio-units")]
/// The Carbon views the audio unit has
pub const UNIT_UI_COMPONENT_LIST: Property<
    Vec<ComponentDescription>,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_GetUIComponentList,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_component_description,
    encode_vec_component_description,
);

#[cfg(feature = "audio-units")]
/// The Carbon views the audio unit has
///
/// Provide the bus as the element
///
/// Input scoped
pub const UNIT_INPUT_UI_COMPONENT_LIST: Property<
    Vec<ComponentDescription>,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_GetUIComponentList, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_vec_component_description,
    encode_vec_component_description,
);

#[cfg(feature = "audio-units")]
/// The Carbon views the audio unit has
///
/// Provide the bus as the element
///
/// Output scoped
pub const UNIT_OUTPUT_UI_COMPONENT_LIST: Property<
    Vec<ComponentDescription>,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_GetUIComponentList,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_vec_component_description,
    encode_vec_component_description,
);

#[cfg(feature = "audio-units")]
/// The order of the channels on the bus
///
/// Provide the bus as the element
/// Returns an error when the audio unit supports a layout but none is set
///
/// Input scoped
pub const UNIT_INPUT_AUDIO_CHANNEL_LAYOUT: Property<
    ChannelLayout,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_AudioChannelLayout, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_channel_layout,
    encode_channel_layout,
);

#[cfg(feature = "audio-units")]
/// The order of the channels on the bus
///
/// Provide the bus as the element
/// Returns an error when the audio unit supports a layout but none is set
///
/// Output scoped
pub const UNIT_OUTPUT_AUDIO_CHANNEL_LAYOUT: Property<
    ChannelLayout,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_AudioChannelLayout,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_channel_layout,
    encode_channel_layout,
);

#[cfg(feature = "audio-units")]
/// The time in seconds until the output is silent after the input ends
pub const UNIT_TAIL_TIME: Property<f64, Unit, ReadOnly, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_TailTime, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<f64>() as u32),
    read_f64,
    encode_f64,
);

#[cfg(feature = "audio-units")]
/// Whether the input passes straight through to the output
pub const UNIT_BYPASS_EFFECT: Property<bool, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_BypassEffect, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The `OSStatus` of the last render that failed
///
/// Listen to hear about render errors as they happen
pub const UNIT_LAST_RENDER_ERROR: Property<i32, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_LastRenderError, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<i32>() as u32),
        read_i32,
        encode_i32,
    );

#[cfg(feature = "audio-units")]
/// The callback that provides input to the bus
///
/// Provide the bus as the element
/// Write-only
///
/// Input scoped
pub const UNIT_INPUT_SET_RENDER_CALLBACK: Property<
    UnitRenderCallback,
    Unit,
    WriteOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_write_only,
    encode_unit_render_callback,
);

#[cfg(feature = "audio-units")]
/// The presets the audio unit comes with
///
/// Write one to `UNIT_PRESENT_PRESET` to use it
pub const UNIT_FACTORY_PRESETS: Property<Vec<UnitPreset>, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_FactoryPresets, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_vec_unit_preset,
        encode_vec_unit_preset,
    );

#[cfg(feature = "audio-units")]
/// Where the host is using the audio unit, such as the name of a track
pub const UNIT_CONTEXT_NAME: Property<String, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_ContextName, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

#[cfg(feature = "audio-units")]
/// The quality of the rendering, from `0` to `127`
///
/// Lower values use less CPU
pub const UNIT_RENDER_QUALITY: Property<u32, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_RenderQuality, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

#[cfg(feature = "audio-units")]
/// The callbacks the audio unit uses to ask the host about beat and transport
///
/// Write-only
pub const UNIT_HOST_CALLBACKS: Property<UnitHostCallbacks, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_HostCallbacks, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_unit_host_callbacks,
    );

#[cfg(feature = "audio-units")]
/// Whether the audio unit processes its input in the same buffer
pub const UNIT_IN_PLACE_PROCESSING: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_InPlaceProcessing, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The name of the element
pub const UNIT_ELEMENT_NAME: Property<String, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_ElementName, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

#[cfg(feature = "audio-units")]
/// The name of the element
///
/// Provide the bus as the element
///
/// Input scoped
pub const UNIT_INPUT_ELEMENT_NAME: Property<String, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_ElementName, kAudioUnitScope_Input),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// The name of the element
///
/// Provide the bus as the element
///
/// Output scoped
pub const UNIT_OUTPUT_ELEMENT_NAME: Property<String, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_ElementName, kAudioUnitScope_Output),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// The bundle and class names of the audio unit's Cocoa views
pub const UNIT_COCOA_UI: Property<CocoaViewInfo, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_cocoa_view_info,
        encode_cocoa_view_info,
    );

#[cfg(feature = "audio-units")]
/// The channel layouts the bus supports
///
/// Provide the bus as the element
/// `UseChannelDescriptions` means custom layouts are supported too
///
/// Input scoped
pub const UNIT_INPUT_SUPPORTED_CHANNEL_LAYOUT_TAGS: Property<
    Vec<ChannelLayoutTag>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SupportedChannelLayoutTags,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_vec_channel_layout_tag,
    encode_vec_channel_layout_tag,
);

#[cfg(feature = "audio-units")]
/// The channel layouts the bus supports
///
/// Provide the bus as the element
/// `UseChannelDescriptions` means custom layouts are supported too
///
/// Output scoped
pub const UNIT_OUTPUT_SUPPORTED_CHANNEL_LAYOUT_TAGS: Property<
    Vec<ChannelLayoutTag>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SupportedChannelLayoutTags,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_vec_channel_layout_tag,
    encode_vec_channel_layout_tag,
);

#[cfg(feature = "audio-units")]
/// A shortened name for a parameter
///
/// Use with `translate`, passing the parameter ID and the length you want
pub const UNIT_PARAMETER_ID_NAME: Property<UnitParameterName, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ParameterIDName, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_unit_parameter_name,
        encode_unit_parameter_name,
    );

#[cfg(feature = "audio-units")]
/// A shortened name for a parameter
///
/// Provide the bus as the element
/// Use with `translate`, passing the parameter ID and the length you want
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_ID_NAME: Property<
    UnitParameterName,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_ParameterIDName, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_unit_parameter_name,
    encode_unit_parameter_name,
);

#[cfg(feature = "audio-units")]
/// A shortened name for a parameter
///
/// Provide the bus as the element
/// Use with `translate`, passing the parameter ID and the length you want
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_ID_NAME: Property<
    UnitParameterName,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_ParameterIDName, kAudioUnitScope_Output),
    PropertySize::Unknown,
    read_unit_parameter_name,
    encode_unit_parameter_name,
);

#[cfg(feature = "audio-units")]
/// The name of a group of parameters
///
/// Use with `translate`, passing the clump ID from `PARAMETER_INFO`
pub const UNIT_PARAMETER_CLUMP_NAME: Property<UnitParameterName, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_ParameterClumpName,
            kAudioUnitScope_Global,
        ),
        PropertySize::Unknown,
        read_unit_parameter_name,
        encode_unit_parameter_name,
    );

#[cfg(feature = "audio-units")]
/// The name of a group of parameters
///
/// Provide the bus as the element
/// Use with `translate`, passing the clump ID from `PARAMETER_INFO`
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_CLUMP_NAME: Property<
    UnitParameterName,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_ParameterClumpName, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_unit_parameter_name,
    encode_unit_parameter_name,
);

#[cfg(feature = "audio-units")]
/// The name of a group of parameters
///
/// Provide the bus as the element
/// Use with `translate`, passing the clump ID from `PARAMETER_INFO`
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_CLUMP_NAME: Property<
    UnitParameterName,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterClumpName,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_unit_parameter_name,
    encode_unit_parameter_name,
);

#[cfg(feature = "audio-units")]
/// The preset the audio unit is using
///
/// Negative preset numbers are user presets
pub const UNIT_PRESENT_PRESET: Property<UnitPreset, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_PresentPreset, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_unit_preset,
        encode_unit_preset,
    );

#[cfg(feature = "audio-units")]
/// The preset the audio unit is using
///
/// Provide the part as the element
/// Negative preset numbers are user presets
///
/// Part scoped
pub const UNIT_PART_PRESENT_PRESET: Property<UnitPreset, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_PresentPreset, kAudioUnitScope_Part),
        PropertySize::Unknown,
        read_unit_preset,
        encode_unit_preset,
    );

#[cfg(feature = "audio-units")]
/// Whether the audio unit is rendering offline, such as to a file
pub const UNIT_OFFLINE_RENDER: Property<bool, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_OfflineRender, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The text to display for a value of a parameter
///
/// Use with `translate`, passing the parameter ID and value
/// No text means the value should be displayed as it is
pub const UNIT_PARAMETER_STRING_FROM_VALUE: Property<
    UnitParameterString,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterStringFromValue,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_unit_parameter_string,
    encode_unit_parameter_string,
);

#[cfg(feature = "audio-units")]
/// The text to display for a value of a parameter
///
/// Provide the bus as the element
/// Use with `translate`, passing the parameter ID and value
/// No text means the value should be displayed as it is
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_STRING_FROM_VALUE: Property<
    UnitParameterString,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterStringFromValue,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_unit_parameter_string,
    encode_unit_parameter_string,
);

#[cfg(feature = "audio-units")]
/// The text to display for a value of a parameter
///
/// Provide the bus as the element
/// Use with `translate`, passing the parameter ID and value
/// No text means the value should be displayed as it is
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_STRING_FROM_VALUE: Property<
    UnitParameterString,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterStringFromValue,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_unit_parameter_string,
    encode_unit_parameter_string,
);

#[cfg(feature = "audio-units")]
/// The value of a parameter from its display text
///
/// Use with `translate`, passing the parameter ID and text
pub const UNIT_PARAMETER_VALUE_FROM_STRING: Property<
    UnitParameterValue,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterValueFromString,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_unit_parameter_value,
    encode_unit_parameter_value,
);

#[cfg(feature = "audio-units")]
/// The value of a parameter from its display text
///
/// Provide the bus as the element
/// Use with `translate`, passing the parameter ID and text
///
/// Input scoped
pub const UNIT_INPUT_PARAMETER_VALUE_FROM_STRING: Property<
    UnitParameterValue,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterValueFromString,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_unit_parameter_value,
    encode_unit_parameter_value,
);

#[cfg(feature = "audio-units")]
/// The value of a parameter from its display text
///
/// Provide the bus as the element
/// Use with `translate`, passing the parameter ID and text
///
/// Output scoped
pub const UNIT_OUTPUT_PARAMETER_VALUE_FROM_STRING: Property<
    UnitParameterValue,
    Unit,
    ReadOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterValueFromString,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_unit_parameter_value,
    encode_unit_parameter_value,
);

#[cfg(feature = "audio-units")]
/// The path of the audio unit's icon
pub const UNIT_ICON_LOCATION: Property<PathBuf, Unit, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioUnitProperty_IconLocation, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_path,
    encode_path,
);

#[cfg(feature = "audio-units")]
/// The time in seconds between the audio on the bus and it being captured or
/// heard
///
/// Provide the bus as the element
/// `0` means there is no latency or it is unknown
/// Write-only
///
/// Input scoped
pub const UNIT_INPUT_PRESENTATION_LATENCY: Property<f64, Unit, WriteOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioUnitProperty_PresentationLatency,
            kAudioUnitScope_Input,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_write_only,
        encode_f64,
    );

#[cfg(feature = "audio-units")]
/// The time in seconds between the audio on the bus and it being captured or
/// heard
///
/// Provide the bus as the element
/// `0` means there is no latency or it is unknown
/// Write-only
///
/// Output scoped
pub const UNIT_OUTPUT_PRESENTATION_LATENCY: Property<f64, Unit, WriteOnly, Silent, NeedElement> =
    Property::new(
        address(
            kAudioUnitProperty_PresentationLatency,
            kAudioUnitScope_Output,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_write_only,
        encode_f64,
    );

#[cfg(feature = "audio-units")]
/// The parameters that change along with a meta parameter
pub const UNIT_DEPENDENT_PARAMETERS: Property<
    Vec<DependentParameter>,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_DependentParameters,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_dependent_parameter,
    encode_vec_dependent_parameter,
);

#[cfg(feature = "audio-units")]
/// The parameters that change along with a meta parameter
///
/// Provide the bus as the element
///
/// Input scoped
pub const UNIT_INPUT_DEPENDENT_PARAMETERS: Property<
    Vec<DependentParameter>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_DependentParameters,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_vec_dependent_parameter,
    encode_vec_dependent_parameter,
);

#[cfg(feature = "audio-units")]
/// The parameters that change along with a meta parameter
///
/// Provide the bus as the element
///
/// Output scoped
pub const UNIT_OUTPUT_DEPENDENT_PARAMETERS: Property<
    Vec<DependentParameter>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_DependentParameters,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_vec_dependent_parameter,
    encode_vec_dependent_parameter,
);

#[cfg(feature = "audio-units")]
/// The name and version of the app hosting the audio unit
///
/// Set it as early as possible
/// Write-only
pub const UNIT_HOST_IDENTIFIER: Property<UnitHostIdentifier, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_AUHostIdentifier, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_unit_host_identifier,
    );

#[cfg(feature = "audio-units")]
/// The names of the MIDI outputs the audio unit has
pub const UNIT_MIDI_OUTPUT_CALLBACK_INFO: Property<
    Vec<String>,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_MIDIOutputCallbackInfo,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_string,
    encode_vec_string,
);

#[cfg(feature = "audio-units")]
/// The callback that receives MIDI from the audio unit
///
/// Write-only
pub const UNIT_MIDI_OUTPUT_CALLBACK: Property<
    MIDIOutputCallback,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_MIDIOutputCallback,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_midi_output_callback,
);

#[cfg(feature = "audio-units")]
/// The callback told which input samples ended up in each render's output
///
/// Only useful for units that change time, such as varispeed
/// Can't be read back, because a closure can't be recovered from CoreAudio
pub const UNIT_INPUT_SAMPLES_IN_OUTPUT: Property<
    InputSamplesInOutputCallback,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_InputSamplesInOutput,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_input_samples_in_output_callback,
);

#[cfg(feature = "audio-units")]
/// The complete state of the audio unit as saved in a document
///
/// When opening a document, try this first and fall back to
/// `UNIT_CLASS_INFO` if the unit returns an error
pub const UNIT_CLASS_INFO_FROM_DOCUMENT: Property<
    PropertyList,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_ClassInfoFromDocument,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_dictionary,
    encode_dictionary,
);

#[cfg(feature = "audio-units")]
/// Whether the bus allocates its own buffer
///
/// Provide the bus as the element
/// Can't be changed while the audio unit is initialised
///
/// Input scoped
pub const UNIT_INPUT_SHOULD_ALLOCATE_BUFFER: Property<
    bool,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ShouldAllocateBuffer,
        kAudioUnitScope_Input,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// Whether the bus allocates its own buffer
///
/// Provide the bus as the element
/// Can't be changed while the audio unit is initialised
///
/// Output scoped
pub const UNIT_OUTPUT_SHOULD_ALLOCATE_BUFFER: Property<
    bool,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_ShouldAllocateBuffer,
        kAudioUnitScope_Output,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The frequency response of the audio unit, for drawing a graph
///
/// Use with `translate`, passing up to 1024 frequencies to measure
pub const UNIT_FREQUENCY_RESPONSE: Property<
    Vec<FrequencyResponseBin>,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(kAudioUnitProperty_FrequencyResponse, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_vec_frequency_response_bin,
    encode_vec_frequency_response_bin,
);

#[cfg(feature = "audio-units")]
/// The frequency response of the audio unit, for drawing a graph
///
/// Provide the bus as the element
/// Use with `translate`, passing up to 1024 frequencies to measure
///
/// Input scoped
pub const UNIT_INPUT_FREQUENCY_RESPONSE: Property<
    Vec<FrequencyResponseBin>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_FrequencyResponse, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_vec_frequency_response_bin,
    encode_vec_frequency_response_bin,
);

#[cfg(feature = "audio-units")]
/// The frequency response of the audio unit, for drawing a graph
///
/// Provide the bus as the element
/// Use with `translate`, passing up to 1024 frequencies to measure
///
/// Output scoped
pub const UNIT_OUTPUT_FREQUENCY_RESPONSE: Property<
    Vec<FrequencyResponseBin>,
    Unit,
    ReadOnly,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_FrequencyResponse, kAudioUnitScope_Output),
    PropertySize::Unknown,
    read_vec_frequency_response_bin,
    encode_vec_frequency_response_bin,
);

#[cfg(feature = "audio-units")]
/// How often and for how long to plot a parameter's history
pub const UNIT_PARAMETER_HISTORY_INFO: Property<
    UnitParameterHistory,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_ParameterHistoryInfo,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_unit_parameter_history,
    encode_unit_parameter_history,
);

#[cfg(feature = "audio-units")]
/// A name the host gives this instance of the audio unit
pub const UNIT_NICK_NAME: Property<String, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_NickName, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

#[cfg(feature = "audio-units")]
/// Asks a version 3 audio unit for its view controller
///
/// Write-only
pub const UNIT_REQUEST_VIEW_CONTROLLER: Property<
    ViewControllerRequest,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_RequestViewController,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_view_controller_request,
);

#[cfg(feature = "audio-units")]
/// The most important parameters of the audio unit
///
/// The size of the buffer decides how many are returned
pub const UNIT_PARAMETERS_FOR_OVERVIEW: Property<
    Vec<UnitParameter>,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_ParametersForOverview,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_unit_parameter,
    encode_vec_unit_parameter,
);

#[cfg(feature = "audio-units")]
/// Whether the audio unit supports MIDI Polyphonic Expression
pub const UNIT_SUPPORTS_MPE: Property<bool, Unit, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioUnitProperty_SupportsMPE, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The block the system calls when the render context changes
///
/// Only for the system: hosts must not call it
pub const UNIT_RENDER_CONTEXT_OBSERVER: Property<
    RenderContextObserver,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_RenderContextObserver,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_render_context_observer,
    encode_render_context_observer,
);

#[cfg(feature = "audio-units")]
/// The sample time of the most recent render
pub const UNIT_LAST_RENDER_SAMPLE_TIME: Property<f64, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_LastRenderSampleTime,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<f64>() as u32),
        read_f64,
        encode_f64,
    );

#[cfg(feature = "audio-units")]
/// Whether the audio unit runs in another process
pub const UNIT_LOADED_OUT_OF_PROCESS: Property<bool, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_LoadedOutOfProcess,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The block that receives MIDI event lists from the audio unit
///
/// Set `UNIT_HOST_MIDI_PROTOCOL` first, then this, then initialise the unit
/// Write-only
pub const UNIT_MIDI_OUTPUT_EVENT_LIST_CALLBACK: Property<
    MIDIEventListCallback,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_MIDIOutputEventListCallback,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_midi_event_list_callback,
);

#[cfg(feature = "audio-units")]
/// The MIDI protocol the audio unit receives
pub const UNIT_MIDI_PROTOCOL: Property<MIDIProtocol, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_AudioUnitMIDIProtocol,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_midi_protocol,
        encode_midi_protocol,
    );

#[cfg(feature = "audio-units")]
/// The MIDI protocol the host wants to receive
///
/// Can't be changed while the audio unit is initialised
/// Write-only
pub const UNIT_HOST_MIDI_PROTOCOL: Property<MIDIProtocol, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_HostMIDIProtocol, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_write_only,
        encode_midi_protocol,
    );

#[cfg(feature = "audio-units")]
/// How large the audio unit's MIDI output buffer should be
pub const UNIT_MIDI_OUTPUT_BUFFER_SIZE_HINT: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_MIDIOutputBufferSizeHint,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The block that receives remote control events from a node app
///
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
/// Can't be read back, because a closure can't be recovered from CoreAudio
pub const UNIT_REMOTE_CONTROL_EVENT_LISTENER: Property<
    RemoteControlEventListener,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_RemoteControlEventListener,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_remote_control_event_listener,
);

#[cfg(feature = "audio-units")]
/// Whether the audio unit is connected to another app
///
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
pub const UNIT_IS_INTER_APP_CONNECTED: Property<bool, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_IsInterAppConnected,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The URL that opens the app at the other end of the connection
///
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
pub const UNIT_PEER_URL: Property<String, Unit, ReadOnly, Silent, NoExtra> = Property::new(
    address(kAudioUnitProperty_PeerURL, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_url,
    encode_url,
);

// ---- Audio unit MIDI mapping constants ----
// Properties of music effects and instruments

#[cfg(feature = "audio-units")]
/// Every mapping from a MIDI message to a parameter
///
/// Writing replaces all existing mappings
pub const UNIT_ALL_PARAMETER_MIDI_MAPPINGS: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_AllParameterMIDIMappings,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_parameter_midi_mapping,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Every mapping from a MIDI message to a parameter
///
/// Provide the bus as the element
/// Writing replaces all existing mappings
///
/// Input scoped
pub const UNIT_INPUT_ALL_PARAMETER_MIDI_MAPPINGS: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_AllParameterMIDIMappings,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_vec_parameter_midi_mapping,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Every mapping from a MIDI message to a parameter
///
/// Provide the bus as the element
/// Writing replaces all existing mappings
///
/// Output scoped
pub const UNIT_OUTPUT_ALL_PARAMETER_MIDI_MAPPINGS: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_AllParameterMIDIMappings,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_vec_parameter_midi_mapping,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Adds mappings from MIDI messages to parameters
///
/// A parameter only has one mapping, so adding another replaces it
/// Write-only
pub const UNIT_ADD_PARAMETER_MIDI_MAPPING: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_AddParameterMIDIMapping,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Adds mappings from MIDI messages to parameters
///
/// Provide the bus as the element
/// A parameter only has one mapping, so adding another replaces it
/// Write-only
///
/// Input scoped
pub const UNIT_INPUT_ADD_PARAMETER_MIDI_MAPPING: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    WriteOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_AddParameterMIDIMapping,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Adds mappings from MIDI messages to parameters
///
/// Provide the bus as the element
/// A parameter only has one mapping, so adding another replaces it
/// Write-only
///
/// Output scoped
pub const UNIT_OUTPUT_ADD_PARAMETER_MIDI_MAPPING: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    WriteOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_AddParameterMIDIMapping,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Removes mappings from MIDI messages to parameters
///
/// Mappings that don't exist are ignored
/// Write-only
pub const UNIT_REMOVE_PARAMETER_MIDI_MAPPING: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_RemoveParameterMIDIMapping,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Removes mappings from MIDI messages to parameters
///
/// Provide the bus as the element
/// Mappings that don't exist are ignored
/// Write-only
///
/// Input scoped
pub const UNIT_INPUT_REMOVE_PARAMETER_MIDI_MAPPING: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    WriteOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_RemoveParameterMIDIMapping,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Removes mappings from MIDI messages to parameters
///
/// Provide the bus as the element
/// Mappings that don't exist are ignored
/// Write-only
///
/// Output scoped
pub const UNIT_OUTPUT_REMOVE_PARAMETER_MIDI_MAPPING: Property<
    Vec<ParameterMIDIMapping>,
    Unit,
    WriteOnly,
    Silent,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_RemoveParameterMIDIMapping,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_vec_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Maps the next MIDI message to a parameter
///
/// Listen to know when the mapping is made, then read it back
/// Reading returns an error until then
pub const UNIT_HOT_MAP_PARAMETER_MIDI_MAPPING: Property<
    ParameterMIDIMapping,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_HotMapParameterMIDIMapping,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_parameter_midi_mapping,
    encode_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Maps the next MIDI message to a parameter
///
/// Provide the bus as the element
/// Listen to know when the mapping is made, then read it back
/// Reading returns an error until then
///
/// Input scoped
pub const UNIT_INPUT_HOT_MAP_PARAMETER_MIDI_MAPPING: Property<
    ParameterMIDIMapping,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_HotMapParameterMIDIMapping,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_parameter_midi_mapping,
    encode_parameter_midi_mapping,
);

#[cfg(feature = "audio-units")]
/// Maps the next MIDI message to a parameter
///
/// Provide the bus as the element
/// Listen to know when the mapping is made, then read it back
/// Reading returns an error until then
///
/// Output scoped
pub const UNIT_OUTPUT_HOT_MAP_PARAMETER_MIDI_MAPPING: Property<
    ParameterMIDIMapping,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_HotMapParameterMIDIMapping,
        kAudioUnitScope_Output,
    ),
    PropertySize::Unknown,
    read_parameter_midi_mapping,
    encode_parameter_midi_mapping,
);

// ---- Music device constants ----
// Properties of instrument units

#[cfg(feature = "audio-units")]
/// The path of the XML file describing the instrument
pub const MUSIC_DEVICE_MIDI_XML_NAMES: Property<PathBuf, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_MIDIXMLNames, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_path,
        encode_path,
    );

#[cfg(feature = "audio-units")]
/// The group a part is assigned to
///
/// Provide the part as the element
pub const MUSIC_DEVICE_PART_GROUP: Property<u32, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kMusicDeviceProperty_PartGroup, kAudioUnitScope_Part),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// Whether events say if they are realtime or scheduled ahead of time
///
/// Changes the sample offset of every event into a bit field
/// Write-only
pub const MUSIC_DEVICE_DUAL_SCHEDULING_MODE: Property<bool, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(
            kMusicDeviceProperty_DualSchedulingMode,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_write_only,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the instrument supports starting and stopping individual notes
pub const MUSIC_DEVICE_SUPPORTS_START_STOP_NOTE: Property<bool, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kMusicDeviceProperty_SupportsStartStopNote,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The number of instruments in the loaded sound bank
///
/// `0` for instruments that only have one sound
pub const MUSIC_DEVICE_INSTRUMENT_COUNT: Property<u32, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_InstrumentCount, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The ID of an instrument in the loaded sound bank
///
/// Provide the index of the instrument as the element, up to
/// `MUSIC_DEVICE_INSTRUMENT_COUNT`
pub const MUSIC_DEVICE_INSTRUMENT_NUMBER: Property<u32, Unit, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(
            kMusicDeviceProperty_InstrumentNumber,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The name of an instrument in the loaded sound bank
///
/// Provide the ID from `MUSIC_DEVICE_INSTRUMENT_NUMBER` as the element
pub const MUSIC_DEVICE_INSTRUMENT_NAME: Property<String, Unit, ReadOnly, Silent, NeedElement> =
    Property::new(
        address(kMusicDeviceProperty_InstrumentName, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_c_string,
        encode_c_string,
    );

#[cfg(feature = "audio-units")]
/// The name of the loaded sound bank
pub const MUSIC_DEVICE_BANK_NAME: Property<String, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_BankName, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// The path of the loaded sound bank
///
/// Documented as read-only on `DLSMusicDevice` and writeable on `AUMIDISynth`
pub const MUSIC_DEVICE_SOUND_BANK_URL: Property<PathBuf, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_SoundBankURL, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_path,
        encode_path,
    );

#[cfg(feature = "audio-units")]
/// The contents of a sound bank to load from memory
pub const MUSIC_DEVICE_SOUND_BANK_DATA: Property<Vec<u8>, Unit, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_SoundBankData, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_bytes,
        encode_bytes,
    );

#[cfg(feature = "audio-units")]
/// Whether samples are streamed from disk instead of loaded into memory
pub const MUSIC_DEVICE_STREAM_FROM_DISK: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_StreamFromDisk, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The raw `FSRef` of the sound bank
///
/// Use `MUSIC_DEVICE_SOUND_BANK_URL` instead
pub const MUSIC_DEVICE_SOUND_BANK_FS_REF: Property<Vec<u8>, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_SoundBankFSRef, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_bytes,
        encode_bytes,
    );

#[cfg(feature = "audio-units")]
/// The output bus a group plays through
///
/// Provide the group as the element
///
/// Deprecated by CoreAudio, with no replacement
pub const MUSIC_DEVICE_GROUP_OUTPUT_BUS: Property<u32, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kMusicDeviceProperty_GroupOutputBus, kAudioUnitScope_Group),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The raw `FSSpec` of the sound bank
///
/// Deprecated by CoreAudio: use `MUSIC_DEVICE_SOUND_BANK_URL` instead
pub const MUSIC_DEVICE_SOUND_BANK_FS_SPEC: Property<Vec<u8>, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kMusicDeviceProperty_SoundBankFSSpec, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_bytes,
        encode_bytes,
    );

#[cfg(feature = "audio-units")]
/// Whether program changes load instruments instead of switching to them
///
/// Turn it off again before starting playback
/// Write-only
pub const MIDI_SYNTH_ENABLE_PRELOAD: Property<bool, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAUMIDISynthProperty_EnablePreload, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_write_only,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Loads an instrument into the sampler from a file
///
/// Write-only
pub const SAMPLER_LOAD_INSTRUMENT: Property<SamplerInstrument, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAUSamplerProperty_LoadInstrument, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_sampler_instrument,
    );

#[cfg(feature = "audio-units")]
/// Makes a new sampler preset from audio files
///
/// Clears the previous preset
/// Write-only
pub const SAMPLER_LOAD_AUDIO_FILES: Property<Vec<PathBuf>, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAUSamplerProperty_LoadAudioFiles, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_vec_path,
    );

#[cfg(feature = "audio-units")]
/// Loads a preset from a sound bank into the sampler
///
/// Write-only
///
/// Deprecated by CoreAudio: use `SAMPLER_LOAD_INSTRUMENT` instead
pub const SAMPLER_LOAD_PRESET_FROM_BANK: Property<
    SamplerBankPreset,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAUSamplerProperty_LoadPresetFromBank,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_sampler_bank_preset,
);

// ---- Offline, panner and migration unit constants ----

#[cfg(feature = "audio-units")]
/// The number of input samples to process
///
/// Writing it resets the audio unit
pub const OFFLINE_UNIT_INPUT_SIZE: Property<u64, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitOfflineProperty_InputSize, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u64>() as u32),
        read_u64,
        encode_u64,
    );

#[cfg(feature = "audio-units")]
/// An estimate of the number of samples the audio unit will output
///
/// Only valid once `OFFLINE_UNIT_INPUT_SIZE` is set
pub const OFFLINE_UNIT_OUTPUT_SIZE: Property<u64, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitOfflineProperty_OutputSize, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u64>() as u32),
        read_u64,
        encode_u64,
    );

#[cfg(feature = "audio-units")]
/// The sample processing starts from
pub const OFFLINE_UNIT_START_OFFSET: Property<u64, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitOfflineProperty_StartOffset,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u64>() as u32),
        read_u64,
        encode_u64,
    );

#[cfg(feature = "audio-units")]
/// Whether the audio unit needs to look through its input before processing
pub const OFFLINE_UNIT_PREFLIGHT_REQUIREMENTS: Property<
    OfflinePreflight,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitOfflineProperty_PreflightRequirements,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_offline_preflight,
    encode_offline_preflight,
);

#[cfg(feature = "audio-units")]
/// The name of the preflight operation, to show to the user
pub const OFFLINE_UNIT_PREFLIGHT_NAME: Property<String, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitOfflineProperty_PreflightName,
            kAudioUnitScope_Global,
        ),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// The gain of a panner at different distances
///
/// Deprecated by CoreAudio, with no replacement
#[allow(deprecated)]
pub const PANNER_DISTANCE_ATTENUATION_DATA: Property<
    Vec<DistanceAttenuation>,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_DistanceAttenuationData,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_distance_attenuation,
    encode_vec_distance_attenuation,
);

#[cfg(feature = "audio-units")]
/// The other plug-ins whose settings the audio unit can take over
pub const MIGRATE_FROM_PLUGIN: Property<
    Vec<OtherPluginDescription>,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(kAudioUnitMigrateProperty_FromPlugin, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_vec_other_plugin_description,
    encode_vec_other_plugin_description,
);

#[cfg(feature = "audio-units")]
/// Converts a parameter value of another plug-in to one of this audio unit
///
/// Use with `translate`, passing the other plug-in's parameter and value
pub const MIGRATE_OLD_AUTOMATION: Property<
    ParameterValueTranslation,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitMigrateProperty_OldAutomation,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_parameter_value_translation,
    encode_parameter_value_translation,
);

// ---- Output and converter unit constants ----

#[cfg(feature = "audio-units")]
/// The algorithm used to convert between sample rates
pub const CONVERTER_SAMPLE_RATE_CONVERTER_COMPLEXITY: Property<
    SampleRateConverterComplexity,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_SampleRateConverterComplexity,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_sample_rate_converter_complexity,
    encode_sample_rate_converter_complexity,
);

#[cfg(feature = "audio-units")]
/// The `AudioObjectID` of the device the unit plays to or records from
pub const OUTPUT_UNIT_CURRENT_DEVICE: Property<
    AudioObjectID,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioOutputUnitProperty_CurrentDevice,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<AudioObjectID>() as u32),
    read_audio_object_id,
    encode_audio_object_id,
);

#[cfg(feature = "audio-units")]
/// Whether the unit is running
pub const OUTPUT_UNIT_IS_RUNNING: Property<bool, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioOutputUnitProperty_IsRunning, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The source channel used for each destination channel
///
/// Provide the bus as the element
/// `-1` leaves a destination channel silent
///
/// Input scoped
pub const OUTPUT_UNIT_INPUT_CHANNEL_MAP: Property<
    Vec<i32>,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioOutputUnitProperty_ChannelMap, kAudioUnitScope_Input),
    PropertySize::Unknown,
    read_vec_i32,
    encode_vec_i32,
);

#[cfg(feature = "audio-units")]
/// The source channel used for each destination channel
///
/// Provide the bus as the element
/// `-1` leaves a destination channel silent
///
/// Output scoped
pub const OUTPUT_UNIT_OUTPUT_CHANNEL_MAP: Property<
    Vec<i32>,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioOutputUnitProperty_ChannelMap, kAudioUnitScope_Output),
    PropertySize::Unknown,
    read_vec_i32,
    encode_vec_i32,
);

#[cfg(feature = "audio-units")]
/// Whether the unit records from its device
///
/// Input is always on element `1`
///
/// Input scoped
pub const OUTPUT_UNIT_INPUT_ENABLE_IO: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        AudioObjectPropertyAddress {
            mSelector: kAudioOutputUnitProperty_EnableIO,
            mScope: kAudioUnitScope_Input,
            mElement: 1,
        },
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the unit plays to its device
///
/// Output is always on element `0`
///
/// Output scoped
pub const OUTPUT_UNIT_OUTPUT_ENABLE_IO: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioOutputUnitProperty_EnableIO, kAudioUnitScope_Output),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the unit's device has input streams
///
/// Input is always on element `1`
///
/// Input scoped
pub const OUTPUT_UNIT_INPUT_HAS_IO: Property<bool, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        AudioObjectPropertyAddress {
            mSelector: kAudioOutputUnitProperty_HasIO,
            mScope: kAudioUnitScope_Input,
            mElement: 1,
        },
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the unit's device has output streams
///
/// Output is always on element `0`
///
/// Output scoped
pub const OUTPUT_UNIT_OUTPUT_HAS_IO: Property<bool, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioOutputUnitProperty_HasIO, kAudioUnitScope_Output),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The time the next start happens at
///
/// Only applies to one start
/// Write-only
pub const OUTPUT_UNIT_START_TIME: Property<UnitStartTime, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioOutputUnitProperty_StartTime, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_unit_start_time,
    );

#[cfg(feature = "audio-units")]
/// The callback told when input is available
///
/// The callback gets no audio: call `AudioUnitRender` to fetch it
/// Can't be read back, because a closure can't be recovered from CoreAudio
pub const OUTPUT_UNIT_SET_INPUT_CALLBACK: Property<
    UnitRenderCallback,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioOutputUnitProperty_SetInputCallback,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_unit_render_callback,
);

#[cfg(feature = "audio-units")]
/// Whether timestamps start from `0` instead of using the device's
pub const OUTPUT_UNIT_START_TIMESTAMPS_AT_ZERO: Property<
    bool,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioOutputUnitProperty_StartTimestampsAtZero,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The OS workgroup the unit's I/O thread belongs to
pub const OUTPUT_UNIT_OS_WORKGROUP: Property<OSWorkgroup, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(kAudioOutputUnitProperty_OSWorkgroup, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_os_workgroup,
        encode_os_workgroup,
    );

#[cfg(feature = "audio-units")]
/// The callbacks that receive MIDI from the host app
///
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
/// Can't be read back, because a closure can't be recovered from CoreAudio
pub const OUTPUT_UNIT_MIDI_CALLBACKS: Property<MIDICallbacks, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioOutputUnitProperty_MIDICallbacks,
            kAudioUnitScope_Global,
        ),
        PropertySize::Unknown,
        read_write_only,
        encode_midi_callbacks,
    );

#[cfg(feature = "audio-units")]
/// Whether the host app receives remote control events
///
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
pub const OUTPUT_UNIT_HOST_RECEIVES_REMOTE_CONTROL_EVENTS: Property<
    bool,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioOutputUnitProperty_HostReceivesRemoteControlEvents,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// Sends a remote control event to the host app
///
/// Write-only
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
pub const OUTPUT_UNIT_REMOTE_CONTROL_TO_HOST: Property<
    RemoteControlEvent,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioOutputUnitProperty_RemoteControlToHost,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_write_only,
    encode_remote_control_event,
);

#[cfg(feature = "audio-units")]
/// Notifies that the host app started or stopped playing or recording
///
/// The value is always `0`, so only listen to it
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
pub const OUTPUT_UNIT_HOST_TRANSPORT_STATE: Property<u32, Unit, ReadOnly, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioOutputUnitProperty_HostTransportState,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The component description the host app used to connect
///
/// Inter-app audio is an iOS feature, so this does nothing useful on macOS
pub const OUTPUT_UNIT_NODE_COMPONENT_DESCRIPTION: Property<
    ComponentDescription,
    Unit,
    ReadOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioOutputUnitProperty_NodeComponentDescription,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_component_description,
    encode_component_description,
);

// ---- Voice processing unit constants ----

#[cfg(feature = "audio-units")]
/// Whether the microphone skips voice processing
///
/// Voice Isolation and Wide Spectrum take priority over it
pub const VOICE_UNIT_BYPASS: Property<bool, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(
        kAUVoiceIOProperty_BypassVoiceProcessing,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// Whether the microphone's gain is adjusted automatically
pub const VOICE_UNIT_ENABLE_AGC: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAUVoiceIOProperty_VoiceProcessingEnableAGC,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the processed microphone signal is muted
pub const VOICE_UNIT_MUTE_OUTPUT: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAUVoiceIOProperty_MuteOutput, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The block told when someone starts or stops talking while muted
/// (macOS 14.0+)
///
/// Mute with `VOICE_UNIT_MUTE_OUTPUT` for this to work
/// Write-only
pub const VOICE_UNIT_MUTED_SPEECH_ACTIVITY_LISTENER: Property<
    MutedSpeechActivityListener,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAUVoiceIOProperty_MutedSpeechActivityEventListener,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_muted_speech_activity_listener,
);

#[cfg(feature = "audio-units")]
/// How much other audio is turned down during voice chat (macOS 14.0+)
pub const VOICE_UNIT_OTHER_AUDIO_DUCKING: Property<
    DuckingConfiguration,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAUVoiceIOProperty_OtherAudioDuckingConfiguration,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_ducking_configuration,
    encode_ducking_configuration,
);

#[cfg(feature = "audio-units")]
/// The quality of the voice processing, from `0` to `127`
///
/// Deprecated by CoreAudio, with no replacement
#[allow(deprecated)]
pub const VOICE_UNIT_QUALITY: Property<u32, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(
        kAUVoiceIOProperty_VoiceProcessingQuality,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

// ---- EQ and mixer unit constants ----

#[cfg(feature = "audio-units")]
/// The number of bands in the equaliser
///
/// Can't be changed while the unit is initialised
pub const EQ_UNIT_NUMBER_OF_BANDS: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAUNBandEQProperty_NumberOfBands, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The most bands the equaliser can have
pub const EQ_UNIT_MAX_NUMBER_OF_BANDS: Property<u32, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(kAUNBandEQProperty_MaxNumberOfBands, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The filter coefficients of the equaliser, five for each band
pub const EQ_UNIT_BIQUAD_COEFFICIENTS: Property<Vec<f64>, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAUNBandEQProperty_BiquadCoefficients,
            kAudioUnitScope_Global,
        ),
        PropertySize::Unknown,
        read_vec_f64,
        encode_vec_f64,
    );

#[cfg(feature = "audio-units")]
/// Whether the mixer measures levels
pub const MIXER_UNIT_METERING_MODE: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_MeteringMode, kAudioUnitScope_Global),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the mixer measures levels
///
/// Provide the bus as the element
///
/// Input scoped
pub const MIXER_UNIT_INPUT_METERING_MODE: Property<bool, Unit, ReadWrite, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_MeteringMode, kAudioUnitScope_Input),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the mixer measures levels
///
/// Provide the bus as the element
///
/// Output scoped
pub const MIXER_UNIT_OUTPUT_METERING_MODE: Property<
    bool,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(kAudioUnitProperty_MeteringMode, kAudioUnitScope_Output),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// Every volume of a matrix mixer
///
/// Holds one more row and column than `MIXER_UNIT_MATRIX_DIMENSIONS`:
/// inputs are in the last column, outputs in the last row, and the global
/// volume in the corner
pub const MIXER_UNIT_MATRIX_LEVELS: Property<Vec<f32>, Unit, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_MatrixLevels, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_vec_f32,
        encode_vec_f32,
    );

#[cfg(feature = "audio-units")]
/// The volume from each input channel to each output channel of a
/// multichannel mixer
///
/// Provide the bus as the element
///
/// Input scoped
pub const MIXER_UNIT_INPUT_MATRIX_LEVELS: Property<Vec<f32>, Unit, ReadWrite, Silent, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_MatrixLevels, kAudioUnitScope_Input),
        PropertySize::Unknown,
        read_vec_f32,
        encode_vec_f32,
    );

#[cfg(feature = "audio-units")]
/// The number of input and output channels of a matrix mixer
pub const MIXER_UNIT_MATRIX_DIMENSIONS: Property<
    MatrixDimensions,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(kAudioUnitProperty_MatrixDimensions, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_matrix_dimensions,
    encode_matrix_dimensions,
);

#[cfg(feature = "audio-units")]
/// The peak since the last read, and whether any sample was infinite or not a
/// number
pub const MIXER_UNIT_METER_CLIPPING: Property<MeterClipping, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_MeterClipping, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_meter_clipping,
        encode_meter_clipping,
    );

#[cfg(feature = "audio-units")]
/// The timestamp that keeps a bus's sample times continuous
///
/// Provide the bus as the element
/// Read it after disconnecting a bus, and write it before reconnecting
/// Can't be used while the bus is rendering
///
/// Input scoped
pub const MIXER_UNIT_INPUT_ANCHOR_TIME_STAMP: Property<Time, Unit, ReadWrite, Silent, NeedElement> =
    Property::new(
        address(
            kAudioUnitProperty_InputAnchorTimeStamp,
            kAudioUnitScope_Input,
        ),
        PropertySize::Unknown,
        read_time,
        encode_time,
    );

// ---- Spatial mixer and audio mix unit constants ----

#[cfg(feature = "audio-units")]
/// The kind of room the reverb simulates
pub const SPATIAL_MIXER_REVERB_ROOM_TYPE: Property<
    ReverbRoomType,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(kAudioUnitProperty_ReverbRoomType, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_reverb_room_type,
    encode_reverb_room_type,
);

#[cfg(feature = "audio-units")]
/// Whether the unit uses its own reverb
///
/// Music devices have it too
pub const SPATIAL_MIXER_USES_INTERNAL_REVERB: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_UsesInternalReverb,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The algorithm that places the bus in space
///
/// Provide the bus as the element
///
/// Input scoped
pub const SPATIAL_MIXER_INPUT_SPATIALIZATION_ALGORITHM: Property<
    SpatializationAlgorithm,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpatializationAlgorithm,
        kAudioUnitScope_Input,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_spatialization_algorithm,
    encode_spatialization_algorithm,
);

#[cfg(feature = "audio-units")]
/// Which extra effects are rendered for the bus
///
/// Also the rendering flags of the deprecated 3D mixer, which has more of them
/// Provide the bus as the element
///
/// Input scoped
pub const SPATIAL_MIXER_INPUT_RENDERING_FLAGS: Property<
    SpatialMixerRenderingFlags,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerRenderingFlags,
        kAudioUnitScope_Input,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_spatial_mixer_rendering_flags,
    encode_spatial_mixer_rendering_flags,
);

#[cfg(feature = "audio-units")]
/// How the channels of the bus are rendered
///
/// Provide the bus as the element
///
/// Input scoped
pub const SPATIAL_MIXER_INPUT_SOURCE_MODE: Property<
    SpatialMixerSourceMode,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerSourceMode,
        kAudioUnitScope_Input,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_spatial_mixer_source_mode,
    encode_spatial_mixer_source_mode,
);

#[cfg(feature = "audio-units")]
/// How the bus gets quieter with distance
///
/// Provide the bus as the element
///
/// Input scoped
pub const SPATIAL_MIXER_INPUT_DISTANCE_PARAMS: Property<
    MixerDistanceParams,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerDistanceParams,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_mixer_distance_params,
    encode_mixer_distance_params,
);

#[cfg(feature = "audio-units")]
/// The curve the bus gets quieter along
///
/// Provide the bus as the element
///
/// Input scoped
pub const SPATIAL_MIXER_INPUT_ATTENUATION_CURVE: Property<
    AttenuationCurve,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerAttenuationCurve,
        kAudioUnitScope_Input,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_attenuation_curve,
    encode_attenuation_curve,
);

#[cfg(feature = "audio-units")]
/// The kind of hardware the audio is rendered for
///
/// Only used with the `UseOutputType` algorithm
/// Audio mix units have it too
pub const SPATIAL_MIXER_OUTPUT_TYPE: Property<
    SpatialMixerOutputType,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerOutputType,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_spatial_mixer_output_type,
    encode_spatial_mixer_output_type,
);

#[cfg(feature = "audio-units")]
/// How a point source sounds from inside the listener's head
///
/// Provide the bus as the element
///
/// Input scoped
pub const SPATIAL_MIXER_INPUT_POINT_SOURCE_IN_HEAD_MODE: Property<
    PointSourceInHeadMode,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerPointSourceInHeadMode,
        kAudioUnitScope_Input,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_point_source_in_head_mode,
    encode_point_source_in_head_mode,
);

#[cfg(feature = "audio-units")]
/// Whether AirPods motion sensors rotate the sound (macOS 12.3+)
pub const SPATIAL_MIXER_ENABLE_HEAD_TRACKING: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_SpatialMixerEnableHeadTracking,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether to use the listener's personal spatial audio profile (macOS 13.0+)
pub const SPATIAL_MIXER_PERSONALIZED_HRTF_MODE: Property<
    PersonalizedHRTFMode,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerPersonalizedHRTFMode,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_personalized_hrtf_mode,
    encode_personalized_hrtf_mode,
);

#[cfg(feature = "audio-units")]
/// Whether a personal spatial audio profile is in use (macOS 14.0+)
///
/// Only reliable once the unit is initialised
pub const SPATIAL_MIXER_IS_USING_PERSONALIZED_HRTF: Property<
    bool,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_SpatialMixerAnyInputIsUsingPersonalizedHRTF,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The remix metadata from the audio file, or `None` if the unit hasn't been
/// given any (macOS 26.0+)
///
/// Only for Apple's `AUAudioMix`, which is `aufc` `amix` `appl`
/// `AUSpatialMixer` uses the same number for something private, so reading this
/// from one returns [`ErrorKind::DataConversion`](crate::ErrorKind::DataConversion)
///
/// Writing metadata the unit can't use returns an error if it's initialised, or
/// makes initialising it fail if it isn't
pub const AUDIO_MIX_SPATIAL_METADATA: Property<
    Option<Vec<u8>>,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAUAudioMixProperty_SpatialAudioMixMetadata,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_optional_data,
    encode_optional_data,
);

#[cfg(feature = "audio-units")]
/// Whether the unit renders to speakers instead of ambisonics (macOS 26.0+)
pub const AUDIO_MIX_ENABLE_SPATIALIZATION: Property<bool, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAUAudioMixProperty_EnableSpatialization,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_bool,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// Whether the bus changes pitch as it moves
///
/// Provide the bus as the element
/// Write-only
///
/// Deprecated by CoreAudio: use the spatial mixer instead
///
/// Input scoped
#[allow(deprecated)]
pub const MIXER_3D_INPUT_DOPPLER_SHIFT: Property<bool, Unit, WriteOnly, Listenable, NeedElement> =
    Property::new(
        address(kAudioUnitProperty_DopplerShift, kAudioUnitScope_Input),
        PropertySize::Known(size_of::<u32>() as u32),
        read_write_only,
        encode_bool,
    );

#[cfg(feature = "audio-units")]
/// The distance attenuation of the bus as raw bytes
///
/// Provide the bus as the element
/// CoreAudio doesn't document the format
///
/// Deprecated by CoreAudio: use the spatial mixer instead
///
/// Input scoped
#[allow(deprecated)]
pub const MIXER_3D_INPUT_DISTANCE_ATTENUATION: Property<
    Vec<u8>,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_3DMixerDistanceAtten,
        kAudioUnitScope_Input,
    ),
    PropertySize::Unknown,
    read_bytes,
    encode_bytes,
);

#[cfg(feature = "audio-units")]
/// The reverb preset as raw bytes
///
/// CoreAudio doesn't document the format
///
/// Deprecated by CoreAudio: use the spatial mixer instead
#[allow(deprecated)]
pub const MIXER_3D_REVERB_PRESET: Property<Vec<u8>, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ReverbPreset, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_bytes,
        encode_bytes,
    );

#[cfg(feature = "audio-units")]
/// The panning mode
///
/// CoreAudio doesn't document the values
///
/// Deprecated by CoreAudio, with no replacement
pub const MIXER_3D_PANNER_MODE: Property<u32, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_PannerMode, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

#[cfg(feature = "audio-units")]
/// The arrangement of the speakers
///
/// Provide the bus as the element
///
/// Deprecated by CoreAudio: use `UNIT_OUTPUT_AUDIO_CHANNEL_LAYOUT` instead
///
/// Output scoped
pub const MIXER_3D_OUTPUT_SPEAKER_CONFIGURATION: Property<
    SpeakerConfiguration,
    Unit,
    ReadWrite,
    Listenable,
    NeedElement,
> = Property::new(
    address(
        kAudioUnitProperty_SpeakerConfiguration,
        kAudioUnitScope_Output,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_speaker_configuration,
    encode_speaker_configuration,
);

// ---- Player and deferred renderer unit constants ----

#[cfg(feature = "audio-units")]
/// Schedules a buffer to play
///
/// The slice and its buffers must stay alive until it has played
/// Write-only
pub const SCHEDULED_PLAYER_SCHEDULE_SLICE: Property<
    ScheduledAudioSlice,
    Unit,
    WriteOnly,
    Silent,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_ScheduleAudioSlice,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_write_only,
    encode_scheduled_audio_slice,
);

#[cfg(feature = "audio-units")]
/// The time playback starts, which scheduled audio is relative to
///
/// A sample time of `-1` or a host time of `0` starts straight away
pub const SCHEDULED_PLAYER_START_TIME_STAMP: Property<Time, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_ScheduleStartTimeStamp,
            kAudioUnitScope_Global,
        ),
        PropertySize::Unknown,
        read_time,
        encode_time,
    );

#[cfg(feature = "audio-units")]
/// The time since playback started
///
/// The sample time is `-1` before then
pub const SCHEDULED_PLAYER_CURRENT_PLAY_TIME: Property<Time, Unit, ReadOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_CurrentPlayTime, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_time,
        encode_time,
    );

#[cfg(feature = "audio-units")]
/// The open files to play
///
/// Can't be changed during playback, and the files must stay open
/// Write-only
pub const FILE_PLAYER_FILE_IDS: Property<Vec<AudioFile>, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_ScheduledFileIDs, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_write_only,
        encode_vec_audio_file,
    );

#[cfg(feature = "audio-units")]
/// Schedules part of a file to play
///
/// Write-only
pub const FILE_PLAYER_FILE_REGION: Property<ScheduledFileRegion, Unit, WriteOnly, Silent, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_ScheduledFileRegion,
            kAudioUnitScope_Global,
        ),
        PropertySize::Unknown,
        read_write_only,
        encode_scheduled_file_region,
    );

#[cfg(feature = "audio-units")]
/// The number of frames to read from disk before playing
///
/// Writing blocks until they are read, and `0` uses the default
/// Write-only
pub const FILE_PLAYER_PRIME: Property<u32, Unit, WriteOnly, Silent, NoExtra> = Property::new(
    address(
        kAudioUnitProperty_ScheduledFilePrime,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_write_only,
    encode_u32,
);

#[cfg(feature = "audio-units")]
/// The size of each disk buffer in frames
///
/// CoreAudio doesn't implement it yet
pub const FILE_PLAYER_BUFFER_SIZE_FRAMES: Property<u32, Unit, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_ScheduledFileBufferSizeFrames,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The number of disk buffers
///
/// CoreAudio doesn't implement it yet
pub const FILE_PLAYER_NUMBER_BUFFERS: Property<u32, Unit, ReadWrite, Silent, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_ScheduledFileNumberBuffers,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The number of frames to pull from the input at a time
///
/// Must be at least as large as the downstream unit's
pub const DEFERRED_RENDERER_PULL_SIZE: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_DeferredRendererPullSize,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// The number of frames of latency to add
pub const DEFERRED_RENDERER_EXTRA_LATENCY: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_DeferredRendererExtraLatency,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

#[cfg(feature = "audio-units")]
/// How long to wait for late audio, in frames
///
/// Rendering fails if the audio still isn't ready
pub const DEFERRED_RENDERER_WAIT_FRAMES: Property<u32, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(
            kAudioUnitProperty_DeferredRendererWaitFrames,
            kAudioUnitScope_Global,
        ),
        PropertySize::Known(size_of::<u32>() as u32),
        read_u32,
        encode_u32,
    );

// ---- Network unit constants ----

#[cfg(feature = "audio-units")]
/// The host to receive audio from
///
/// Bonjour names must be resolved first
pub const NET_RECEIVE_HOSTNAME: Property<String, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAUNetReceiveProperty_Hostname, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// The password to give the sender
///
/// Leave it empty for no password
pub const NET_RECEIVE_PASSWORD: Property<String, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAUNetReceiveProperty_Password, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// The network port to send from
pub const NET_SEND_PORT_NUMBER: Property<u32, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAUNetSendProperty_PortNum, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

#[cfg(feature = "audio-units")]
/// The format audio is sent in
///
/// Use `NET_SEND_TRANSMISSION_FORMAT_INDEX` for compressed formats, since
/// this can't give a bit rate
pub const NET_SEND_TRANSMISSION_FORMAT: Property<
    StreamDescription,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAUNetSendProperty_TransmissionFormat,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<AudioStreamBasicDescription>() as u32),
    read_stream_description,
    encode_stream_description,
);

#[cfg(feature = "audio-units")]
/// The preset format audio is sent in
pub const NET_SEND_TRANSMISSION_FORMAT_INDEX: Property<
    NetSendFormat,
    Unit,
    ReadWrite,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAUNetSendProperty_TransmissionFormatIndex,
        kAudioUnitScope_Global,
    ),
    PropertySize::Known(size_of::<u32>() as u32),
    read_net_send_format,
    encode_net_send_format,
);

#[cfg(feature = "audio-units")]
/// The name the audio is published under on the network
pub const NET_SEND_SERVICE_NAME: Property<String, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAUNetSendProperty_ServiceName, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_string,
        encode_string,
    );

#[cfg(feature = "audio-units")]
/// Whether the unit is disconnected
///
/// Write `false` to connect and `true` to disconnect
/// Network receive units have it too
pub const NET_SEND_DISCONNECT: Property<bool, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAUNetSendProperty_Disconnect, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_bool,
    encode_bool,
);

#[cfg(feature = "audio-units")]
/// The password receivers must give
///
/// Leave it empty for no password
pub const NET_SEND_PASSWORD: Property<String, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAUNetSendProperty_Password, kAudioUnitScope_Global),
    PropertySize::Unknown,
    read_string,
    encode_string,
);

// ---- Deprecated audio unit constants ----

#[cfg(feature = "audio-units")]
/// The sample rate conversion algorithm as a four-character code
///
/// Deprecated by CoreAudio: use
/// `CONVERTER_SAMPLE_RATE_CONVERTER_COMPLEXITY` instead
pub const UNIT_SRC_ALGORITHM: Property<u32, Unit, ReadWrite, Listenable, NoExtra> = Property::new(
    address(kAudioUnitProperty_SRCAlgorithm, kAudioUnitScope_Global),
    PropertySize::Known(size_of::<u32>() as u32),
    read_u32,
    encode_u32,
);

#[cfg(feature = "audio-units")]
/// The mappings from MIDI controllers to parameters
///
/// Deprecated by CoreAudio: use `UNIT_ALL_PARAMETER_MIDI_MAPPINGS` instead
pub const UNIT_MIDI_CONTROL_MAPPING: Property<
    Vec<MIDIControlMapping>,
    Unit,
    ReadOnly,
    Listenable,
    NoExtra,
> = Property::new(
    address(
        kAudioUnitProperty_MIDIControlMapping,
        kAudioUnitScope_Global,
    ),
    PropertySize::Unknown,
    read_vec_midi_control_mapping,
    encode_vec_midi_control_mapping,
);

#[cfg(feature = "audio-units")]
/// The preset the audio unit is using
///
/// The audio unit keeps ownership of the name, so it must not be released
///
/// Deprecated by CoreAudio: use `UNIT_PRESENT_PRESET` instead
pub const UNIT_CURRENT_PRESET: Property<UnitPreset, Unit, ReadWrite, Listenable, NoExtra> =
    Property::new(
        address(kAudioUnitProperty_CurrentPreset, kAudioUnitScope_Global),
        PropertySize::Unknown,
        read_borrowed_unit_preset,
        encode_unit_preset,
    );
