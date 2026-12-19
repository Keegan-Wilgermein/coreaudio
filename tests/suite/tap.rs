//! # Tap
//!
//! Process taps and their descriptions, along with listeners on the system's
//! list of taps
//!
//! The taps are private and never read, so nothing is heard or recorded

use super::CHANGE_TIMEOUT;
use coreaudio::{
    AudioObject, ProcessTap, SYSTEM_TAP_LIST, System, TAP_DESCRIPTION, TAP_FORMAT, TAP_UID,
    TapDescription, TapMute,
};
use std::sync::mpsc;

/// Runs every tap test
pub fn run() {
    description();
    listeners();
}

/// The description a tap reports is the one it was made from
fn description() {
    let mut description = TapDescription::stereo_global(&[]);
    description.name = "coreaudio test".to_string();
    assert_eq!(description.mute, TapMute::Unmuted);

    let tap = ProcessTap::new(&description).unwrap();
    let read = tap.tap().get_property(TAP_DESCRIPTION).unwrap();
    assert_eq!(read.name, description.name);
    assert_eq!(read.processes, description.processes);
    assert_eq!(read.mute, description.mute);
    assert!(read.exclusive && read.private && read.mixdown && !read.mono);

    assert_eq!(tap.tap().get_property(TAP_UID).unwrap(), tap.uid());
    assert_eq!(
        tap.tap()
            .get_property(TAP_FORMAT)
            .unwrap()
            .channels_per_frame(),
        2
    );
}

/// Making a tap changes the list, which every kind of listener hears about
fn listeners() {
    let system = AudioObject::<System>::default();
    let listener = system.add_listener(SYSTEM_TAP_LIST).unwrap();
    let stateless = system.add_stateless_listener(SYSTEM_TAP_LIST).unwrap();
    let (sender, receiver) = mpsc::channel();
    let callback = system
        .add_listener_with(SYSTEM_TAP_LIST, move |taps| {
            let _ = sender.send(taps);
        })
        .unwrap();

    let tap = ProcessTap::new(&TapDescription::stereo_global(&[])).unwrap();

    // Something else may be changing the list as well, so wait for this tap
    let id = tap.tap().id();
    while !listener
        .block_for_duration(CHANGE_TIMEOUT)
        .unwrap()
        .contains(&id)
    {}
    while !receiver
        .recv_timeout(CHANGE_TIMEOUT)
        .unwrap()
        .unwrap()
        .contains(&id)
    {}
    stateless.block_for_duration(CHANGE_TIMEOUT).unwrap();

    drop(callback);
    // The closure went with the listener, and the sender with the closure
    while receiver.recv_timeout(CHANGE_TIMEOUT).is_ok() {}
    assert!(matches!(
        receiver.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
}
