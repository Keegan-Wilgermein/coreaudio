//! Process taps: the audio a set of processes output, captured before it's
//! mixed into any device (macOS 14.2+)
//!
//! A tap is read through a private aggregate device
//! ([`AppTapAggregateDevice::with_tap`](crate::AppTapAggregateDevice::with_tap)), which
//! turns it into an ordinary input device
//!
//! Tapping needs the user's System Audio Recording permission (Privacy &
//! Security)
//! Without it a tap is still created, but delivers silence — and a muting tap
//! still mutes
//! Check the permission before tapping

#![allow(unsafe_code)]

// ---- Imports ------------
use crate::{
    encode::struct_bytes,
    errors::{CoreAudioError, ErrorKind, OSStatusCheck},
    object::{AudioObject, Process, Tap},
    property::{Qualifier, TAP_UID},
    raw::{FromRaw, IntoRaw},
    read::read_struct,
};
use objc2::{AllocAnyThread, rc::Retained, runtime::NSObjectProtocol, sel};
use objc2_core_audio::AudioObjectID;
use objc2_core_audio::{
    AudioHardwareCreateProcessTap, AudioHardwareDestroyProcessTap, CATapDescription,
    CATapMuteBehavior,
};
use objc2_foundation::{NSArray, NSNumber, NSString, NSUUID};

// ---- Enums ------------

/// What happens to a tapped process's own output
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
pub enum TapMute {
    /// It keeps playing as normal; the tap gets a copy
    #[default]
    Unmuted,
    /// It's silenced for as long as the tap exists
    Muted,
    /// It's silenced only while the tap is being read
    MutedWhenTapped,
}

impl IntoRaw<CATapMuteBehavior> for TapMute {
    fn into_raw(self) -> CATapMuteBehavior {
        match self {
            TapMute::Unmuted => CATapMuteBehavior::Unmuted,
            TapMute::Muted => CATapMuteBehavior::Muted,
            TapMute::MutedWhenTapped => CATapMuteBehavior::MutedWhenTapped,
        }
    }
}

impl FromRaw<CATapMuteBehavior> for TapMute {
    fn from_raw(value: CATapMuteBehavior) -> Self {
        match value {
            CATapMuteBehavior::Muted => TapMute::Muted,
            CATapMuteBehavior::MutedWhenTapped => TapMute::MutedWhenTapped,
            _ => TapMute::Unmuted,
        }
    }
}

// ---- Structs ------------

/// What a process tap captures, and how
///
/// Make a tap from one with [`ProcessTap::new`], or read and change an existing
/// tap's with [`TAP_DESCRIPTION`](crate::TAP_DESCRIPTION)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TapDescription {
    /// The name of the tap
    pub name: String,
    /// The processes to capture, or to leave out if `exclusive` is on
    pub processes: Vec<AudioObject<Process>>,
    /// The bundle IDs to capture or leave out along with `processes`
    /// Only macOS 26 and later use them
    pub bundle_ids: Vec<String>,
    /// Whether to remember the processes' bundle IDs when they quit, and capture
    /// them again once they're back
    /// Only macOS 26 and later use it
    pub restores_processes: bool,
    /// Whether to capture every process except the listed ones
    pub exclusive: bool,
    /// What happens to the processes' own output
    pub mute: TapMute,
    /// Whether only this process can see the tap
    pub private: bool,
    /// Whether to mix the channels down to mono or stereo
    pub mixdown: bool,
    /// Whether the mixdown is mono rather than stereo
    pub mono: bool,
    /// The UID of the only device to capture, or `None` for all of them
    pub device_uid: Option<String>,
    /// The index of the only stream of that device to capture
    pub stream: Option<u32>,
    /// The tap's UID, for a description that was read from one
    /// Writing the description back keeps it
    uuid: Option<String>,
}

impl TapDescription {
    /// Captures `processes` mixed down to stereo, as a tap only this process can
    /// see
    pub fn stereo_mixdown(processes: &[AudioObject<Process>]) -> Self {
        Self {
            processes: processes.to_vec(),
            private: true,
            mixdown: true,
            ..Self::default()
        }
    }

    /// Captures every process except `processes` mixed down to stereo, as a tap
    /// only this process can see
    pub fn stereo_global(processes: &[AudioObject<Process>]) -> Self {
        Self {
            exclusive: true,
            ..Self::stereo_mixdown(processes)
        }
    }

    /// Captures what `processes` play into stream `stream` of the device with
    /// UID `device_uid`, channel for channel, as a tap only this process can see
    pub fn device_stream(
        processes: &[AudioObject<Process>],
        device_uid: impl Into<String>,
        stream: u32,
    ) -> Self {
        Self {
            processes: processes.to_vec(),
            private: true,
            device_uid: Some(device_uid.into()),
            stream: Some(stream),
            ..Self::default()
        }
    }

    /// Copies what an Objective-C description holds
    fn from_raw(raw: &CATapDescription) -> Self {
        unsafe {
            Self {
                name: raw.name().to_string(),
                processes: raw
                    .processes()
                    .to_vec()
                    .iter()
                    .map(|id| AudioObject::from(id.as_u32()))
                    .collect(),
                bundle_ids: if raw.respondsToSelector(sel!(bundleIDs)) {
                    raw.bundleIDs()
                        .to_vec()
                        .iter()
                        .map(|id| id.to_string())
                        .collect()
                } else {
                    Vec::new()
                },
                restores_processes: raw.respondsToSelector(sel!(isProcessRestoreEnabled))
                    && raw.isProcessRestoreEnabled(),
                exclusive: raw.isExclusive(),
                mute: TapMute::from_raw(raw.isMuted()),
                private: raw.isPrivate(),
                mixdown: raw.isMixdown(),
                mono: raw.isMono(),
                device_uid: raw.deviceUID().map(|uid| uid.to_string()),
                stream: raw.stream().map(|stream| stream.as_u32()),
                uuid: Some(raw.UUID().UUIDString().to_string()),
            }
        }
    }

    /// Makes the Objective-C description CoreAudio takes
    fn to_raw(&self) -> Retained<CATapDescription> {
        unsafe {
            let raw = CATapDescription::new();
            raw.setName(&NSString::from_str(&self.name));
            raw.setProcesses(&process_ids(&self.processes));
            if raw.respondsToSelector(sel!(setBundleIDs:)) {
                let ids: Vec<_> = self
                    .bundle_ids
                    .iter()
                    .map(|id| NSString::from_str(id))
                    .collect();
                raw.setBundleIDs(&NSArray::from_retained_slice(&ids));
            }
            if raw.respondsToSelector(sel!(setProcessRestoreEnabled:)) {
                raw.setProcessRestoreEnabled(self.restores_processes);
            }
            raw.setExclusive(self.exclusive);
            raw.setMuteBehavior(self.mute.into_raw());
            raw.setPrivate(self.private);
            raw.setMixdown(self.mixdown);
            raw.setMono(self.mono);
            raw.setDeviceUID(
                self.device_uid
                    .as_deref()
                    .map(NSString::from_str)
                    .as_deref(),
            );
            raw.setStream(self.stream.map(NSNumber::new_u32).as_deref());
            if let Some(uuid) = &self.uuid
                && let Some(uuid) = NSUUID::from_string(&NSString::from_str(uuid))
            {
                raw.setUUID(&uuid);
            }
            raw
        }
    }
}

/// Reads a `CATapDescription` reference from `bytes` and copies what it holds
///
/// CoreAudio hands the caller ownership of the description, so it is released
/// here
pub(crate) fn read_tap_description(bytes: &[u8]) -> Result<TapDescription, CoreAudioError> {
    let pointer: usize = unsafe { read_struct(bytes) }?;
    unsafe { Retained::from_raw(pointer as *mut CATapDescription) }
        .map(|raw| TapDescription::from_raw(&raw))
        .ok_or_else(|| CoreAudioError::from_error_kind(ErrorKind::DataConversion))
}

/// Encodes a [`TapDescription`] as a reference to a `CATapDescription`
pub(crate) fn encode_tap_description(value: TapDescription) -> Qualifier {
    let raw = value.to_raw();
    Qualifier::holding(struct_bytes(Retained::as_ptr(&raw) as usize), raw)
}

/// A process tap, destroyed when dropped
///
/// Read it through an
/// [`AppTapAggregateDevice`](crate::AppTapAggregateDevice), which turns it into
/// an ordinary input device
///
/// Tapping needs the user's System Audio Recording permission (Privacy &
/// Security)
/// Without it a tap is still created, but delivers silence, and a muting tap
/// still mutes
pub struct ProcessTap {
    tap: AudioObject<Tap>,
    uid: String,
}

impl ProcessTap {
    /// Makes a tap from a description
    ///
    /// The description's name, mute and privacy are used as they are
    pub fn new(description: &TapDescription) -> Result<Self, CoreAudioError> {
        Self::create_raw(&description.to_raw())
    }

    /// Taps `processes` mixed down to stereo, named `name`, with `mute`
    /// applied to their own output
    /// The tap is private to this process
    ///
    /// The mixdown folds every channel of the processes' output into two, so
    /// on a wide device (many channels, most of them silent) it comes out far
    /// quieter than the processes actually play
    /// Use [`device_stream`](Self::device_stream) to capture them as they are
    pub fn stereo_mixdown(
        processes: &[AudioObject<Process>],
        name: &str,
        mute: TapMute,
    ) -> Result<Self, CoreAudioError> {
        let ids = process_ids(processes);
        let description = unsafe {
            CATapDescription::initStereoMixdownOfProcesses(CATapDescription::alloc(), &ids)
        };
        Self::create(&description, name, mute)
    }

    /// Taps what `processes` play into stream `stream` of the device with UID
    /// `device_uid`, channel for channel and at full level: the tap has that
    /// stream's channels and runs at the device's rate
    /// Named `name`, with `mute` applied to their own output; private to this
    /// process
    pub fn device_stream(
        processes: &[AudioObject<Process>],
        device_uid: &str,
        stream: usize,
        name: &str,
        mute: TapMute,
    ) -> Result<Self, CoreAudioError> {
        let ids = process_ids(processes);
        let description = unsafe {
            CATapDescription::initWithProcesses_andDeviceUID_withStream(
                CATapDescription::alloc(),
                &ids,
                &NSString::from_str(device_uid),
                stream as _,
            )
        };
        Self::create(&description, name, mute)
    }

    fn create(
        description: &CATapDescription,
        name: &str,
        mute: TapMute,
    ) -> Result<Self, CoreAudioError> {
        unsafe {
            description.setName(&NSString::from_str(name));
            description.setPrivate(true);
            description.setMuteBehavior(mute.into_raw());
        }
        Self::create_raw(description)
    }

    fn create_raw(description: &CATapDescription) -> Result<Self, CoreAudioError> {
        let mut id: AudioObjectID = 0;
        unsafe { AudioHardwareCreateProcessTap(Some(description), &mut id).check()? };

        let tap = AudioObject::<Tap>::from(id);
        let uid = match tap.get_property(TAP_UID) {
            Ok(uid) => uid,
            Err(error) => {
                unsafe {
                    AudioHardwareDestroyProcessTap(id);
                }
                return Err(error);
            }
        };
        Ok(Self { tap, uid })
    }

    /// The tap object, to read its properties
    pub fn tap(&self) -> AudioObject<Tap> {
        self.tap
    }

    /// The tap's UID, for [`AppTapAggregateDevice::with_tap`](crate::AppTapAggregateDevice::with_tap)
    pub fn uid(&self) -> &str {
        &self.uid
    }
}

/// The process object IDs as the `NSArray<NSNumber>` a tap description takes
fn process_ids(processes: &[AudioObject<Process>]) -> Retained<NSArray<NSNumber>> {
    let ids: Vec<_> = processes
        .iter()
        .map(|process| NSNumber::new_u32(process.id()))
        .collect();
    NSArray::from_retained_slice(&ids)
}

impl Drop for ProcessTap {
    fn drop(&mut self) {
        unsafe {
            AudioHardwareDestroyProcessTap(self.tap.id());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything in a description survives being made into an Objective-C
    /// object and read back
    #[test]
    fn description_round_trip() {
        let description = TapDescription {
            name: "Test".to_string(),
            exclusive: true,
            mute: TapMute::MutedWhenTapped,
            mono: true,
            ..TapDescription::stereo_mixdown(&[AudioObject::from(12), AudioObject::from(34)])
        };
        let read = TapDescription::from_raw(&description.to_raw());
        assert!(read.uuid.is_some());

        // A new description has no UUID until it's made into an object
        assert_eq!(
            TapDescription {
                uuid: None,
                ..read.clone()
            },
            description
        );
        // One that was read keeps the same one
        assert_eq!(TapDescription::from_raw(&read.to_raw()), read);

        let description = TapDescription::device_stream(&[AudioObject::from(12)], "uid", 1);
        let read = TapDescription::from_raw(&description.to_raw());
        assert_eq!(read.device_uid.as_deref(), Some("uid"));
        assert_eq!(read.stream, Some(1));
        assert!(!read.mixdown);
    }
}
