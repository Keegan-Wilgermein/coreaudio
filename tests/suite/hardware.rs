//! # Hardware
//!
//! The less common hardware objects, and the device properties that come back
//! as more than plain data
//!
//! Only reads, so nothing that's connected is changed

use coreaudio::{
    AudioObject, BOX_UID, CLOCK_UID, CONTROL_SCOPE, DEVICE_IO_THREAD_OS_WORKGROUP,
    DEVICE_OUTPUT_IO_PROC_STREAM_USAGE, IOProcStreamUsage, Scope, System,
};

/// Runs every hardware object test
pub fn run() {
    let system = AudioObject::<System>::default();

    boxes(system);
    clocks(system);
    controls(system);
    workgroup(system);
    stream_usage(system);

    // Nothing to check them against, but the lists have to read
    system.plugins().unwrap();
    system.transport_managers().unwrap();
}

/// Every box has a UID and can list its devices
fn boxes(system: AudioObject<System>) {
    for audio_box in system.boxes().unwrap() {
        assert!(!audio_box.get_property(BOX_UID).unwrap().is_empty());
        audio_box.devices().unwrap();
    }
}

fn clocks(system: AudioObject<System>) {
    for clock in system.clocks().unwrap() {
        assert!(!clock.get_property(CLOCK_UID).unwrap().is_empty());
    }
}

/// Every control says which side of its device it's on
fn controls(system: AudioObject<System>) {
    for device in system.devices().unwrap() {
        for control in device.controls().unwrap() {
            control.get_property(CONTROL_SCOPE).unwrap();
        }
    }
}

/// Work runs on the calling thread, and the thread can join again afterwards
fn workgroup(system: AudioObject<System>) {
    let workgroup = system
        .current_device(Scope::Output)
        .unwrap()
        .get_property(DEVICE_IO_THREAD_OS_WORKGROUP)
        .unwrap();

    let thread = std::thread::current().id();
    for _ in 0..2 {
        let joined = workgroup.join(|| std::thread::current().id()).unwrap();
        assert_eq!(joined, thread);
    }
}

/// An IO proc that was never started uses every stream
fn stream_usage(system: AudioObject<System>) {
    let device = system.current_device(Scope::Output).unwrap();
    let streams = device.streams_with_scope(Scope::Output).unwrap().len();
    let io_proc = device.add_io_proc(Scope::Output, |_| {}).unwrap();

    let usage = device
        .translate(
            DEVICE_OUTPUT_IO_PROC_STREAM_USAGE,
            IOProcStreamUsage::new(&io_proc, vec![false; streams]),
        )
        .unwrap();
    assert_eq!(usage.streams(), vec![true; streams]);

    io_proc.remove();
}
