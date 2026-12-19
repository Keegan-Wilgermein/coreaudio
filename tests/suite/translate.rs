//! # Translate
//!
//! Looking up names and objects with a `ValueTranslation`, on every device
//! that's connected

use coreaudio::{
    AudioObject, DEVICE_CLOCK_SOURCE_NAME, DEVICE_CLOCK_SOURCES, DEVICE_OUTPUT_DATA_SOURCE_NAME,
    DEVICE_OUTPUT_DATA_SOURCE_NAME_C_STRING, DEVICE_OUTPUT_DATA_SOURCES, DEVICE_UID, Device,
    MissingElement, PLUGIN_BUNDLE_ID, SYSTEM_DEVICE_FOR_UID, SYSTEM_PLUGIN_FOR_BUNDLE_ID, System,
};

/// Runs every translation test
pub fn run() {
    let system = AudioObject::<System>::default();
    let devices = system.devices().unwrap();

    device_for_uid(system, &devices);
    plugin_for_bundle_id(system);
    source_names(&devices);
}

/// A string goes in and an ID comes out
fn device_for_uid(system: AudioObject<System>, devices: &[AudioObject<Device>]) {
    for device in devices {
        let uid = device.get_property(DEVICE_UID).unwrap();
        let found = system
            .translate(SYSTEM_DEVICE_FOR_UID, uid.clone().into())
            .unwrap();
        assert_eq!(found.input(), &uid);
        assert_eq!(found.output(), Some(&device.id()));
    }

    // Not an error, just nothing found
    let found = system
        .translate(SYSTEM_DEVICE_FOR_UID, "no such device".to_string().into())
        .unwrap();
    assert_eq!(found.output(), None);

    // There's nothing to look up, but it mustn't crash
    assert!(system.get_property(SYSTEM_DEVICE_FOR_UID).is_err());
}

fn plugin_for_bundle_id(system: AudioObject<System>) {
    for plugin in system.plugins().unwrap() {
        let bundle_id = plugin.get_property(PLUGIN_BUNDLE_ID).unwrap();
        let found = system
            .translate(SYSTEM_PLUGIN_FOR_BUNDLE_ID, bundle_id.into())
            .unwrap();
        assert_eq!(found.output(), Some(&plugin.id()));
    }
}

/// An ID goes in and a string comes out
///
/// Not every device has sources, so this checks the ones that do
fn source_names(devices: &[AudioObject<Device>]) {
    for device in devices {
        for source in device
            .get_property(DEVICE_CLOCK_SOURCES)
            .unwrap_or_default()
        {
            let name = device
                .translate(DEVICE_CLOCK_SOURCE_NAME, source.into())
                .unwrap();
            assert_eq!(name.input(), &source);
            assert!(name.output().is_some_and(|name| !name.is_empty()));
        }

        for source in device
            .get_property(DEVICE_OUTPUT_DATA_SOURCES.for_element(0))
            .unwrap_or_default()
        {
            let name = device
                .translate(DEVICE_OUTPUT_DATA_SOURCE_NAME.for_element(0), source.into())
                .unwrap();
            assert!(name.output().is_some_and(|name| !name.is_empty()));

            // The older property fills in a buffer instead of making a string
            let c_string = device
                .translate(
                    DEVICE_OUTPUT_DATA_SOURCE_NAME_C_STRING.for_element(0),
                    source.into(),
                )
                .unwrap();
            assert_eq!(c_string.output(), name.output());
        }
    }
}
