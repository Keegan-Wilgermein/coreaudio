//! # Listener
//!
//! Every kind of listener, driven by changing the test device's sample rate

use super::CHANGE_TIMEOUT;
use coreaudio::{
    AudioObject, CallbackListener, DEVICE_AVAILABLE_SAMPLE_RATES, DEVICE_NOMINAL_SAMPLE_RATE,
    Device, DeviceAggregateDevice, ErrorKind, MissingQualifier, OBJECT_OWNED_OBJECTS, ReadWrite,
    System,
};
use std::{
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

/// Runs every listener test
pub fn run(device: AudioObject<Device>) {
    let original = device.get_property(DEVICE_NOMINAL_SAMPLE_RATE).unwrap();
    let other = other_rate(device, original);

    property_listener(device, original, other);
    stateless_listener(device, original, other);
    callback_listener(device, original, other);
    one_shot_listener(device, original, other);
    qualified_listener(device);

    assert_eq!(
        device.get_property(DEVICE_NOMINAL_SAMPLE_RATE).unwrap(),
        original
    );
}

/// A supported rate that isn't `current`
fn other_rate(device: AudioObject<Device>, current: f64) -> f64 {
    let available = device.get_property(DEVICE_AVAILABLE_SAMPLE_RATES).unwrap();
    [48000.0, 44100.0]
        .into_iter()
        .find(|rate| {
            *rate != current
                && available
                    .iter()
                    .any(|range| range.get_min() <= *rate && *rate <= range.get_max())
        })
        .expect("the test device should support 44.1 or 48 kHz")
}

fn property_listener(device: AudioObject<Device>, original: f64, other: f64) {
    let listener = device.add_listener(DEVICE_NOMINAL_SAMPLE_RATE).unwrap();

    // Nothing has changed yet
    assert!(listener.latest().is_none());
    assert!(matches!(
        listener
            .block_for_duration(Duration::from_millis(100))
            .unwrap_err()
            .kind(),
        ErrorKind::ListenerTimeout
    ));

    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, other)
        .unwrap();
    assert_eq!(listener.block_for_duration(CHANGE_TIMEOUT).unwrap(), other);

    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, original)
        .unwrap();
    assert_eq!(
        listener.block_for_duration(CHANGE_TIMEOUT).unwrap(),
        original
    );

    // Everything has been taken off the queue
    assert!(listener.all_since_last_check().is_empty());
    listener.remove();
}

/// Only says that something changed, not what it changed to
fn stateless_listener(device: AudioObject<Device>, original: f64, other: f64) {
    let listener = device
        .add_stateless_listener(DEVICE_NOMINAL_SAMPLE_RATE)
        .unwrap();

    // Nothing has changed yet
    assert!(listener.latest().is_none());
    assert_eq!(listener.changes_since_last_check(), 0);

    for rate in [other, original] {
        device
            .set_property(DEVICE_NOMINAL_SAMPLE_RATE, rate)
            .unwrap();
        listener.block_for_duration(CHANGE_TIMEOUT).unwrap();
        assert_eq!(
            device.get_property(DEVICE_NOMINAL_SAMPLE_RATE).unwrap(),
            rate
        );
    }
}

fn callback_listener(device: AudioObject<Device>, original: f64, other: f64) {
    let (sender, receiver) = mpsc::channel();
    let listener = device
        .add_listener_with(DEVICE_NOMINAL_SAMPLE_RATE, move |rate| {
            let _ = sender.send(rate);
        })
        .unwrap();

    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, other)
        .unwrap();
    assert_eq!(
        receiver.recv_timeout(CHANGE_TIMEOUT).unwrap().unwrap(),
        other
    );

    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, original)
        .unwrap();
    assert_eq!(
        receiver.recv_timeout(CHANGE_TIMEOUT).unwrap().unwrap(),
        original
    );

    // Once removed, changes no longer reach the closure
    listener.remove();
    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, other)
        .unwrap();
    assert!(receiver.recv_timeout(Duration::from_millis(500)).is_err());

    restore(device, original);
}

/// A callback can drop its own listener, and keeps what it captured until it
/// returns
fn one_shot_listener(device: AudioObject<Device>, original: f64, other: f64) {
    type Slot = Arc<Mutex<Option<CallbackListener<f64, Device, ReadWrite>>>>;

    let captured = Arc::new(());
    let held = Arc::downgrade(&captured);
    let (sender, receiver) = mpsc::channel();
    let slot = Slot::default();

    let own = slot.clone();
    let listener = device
        .add_listener_with(DEVICE_NOMINAL_SAMPLE_RATE, move |_| {
            let _captured = &captured;
            let listener = own.lock().unwrap().take();
            if listener.is_some() {
                drop(listener);
                let _ = sender.send(held.upgrade().is_some());
            }
        })
        .unwrap();
    *slot.lock().unwrap() = Some(listener);

    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, other)
        .unwrap();
    assert!(receiver.recv_timeout(CHANGE_TIMEOUT).unwrap());

    restore(device, original);
}

/// A listener reads the new value with the qualifier it was given
fn qualified_listener(device: AudioObject<Device>) {
    let system = AudioObject::<System>::default();
    let plugins = || OBJECT_OWNED_OBJECTS.with_qualifier(vec![u32::from_be_bytes(*b"aplg")]);

    let listener = system.add_listener(plugins()).unwrap();
    let aggregate = DeviceAggregateDevice::new("Qualified listener", vec![device], true).unwrap();

    let heard = listener.block_for_duration(CHANGE_TIMEOUT).unwrap();
    assert_eq!(heard, system.get_property(plugins()).unwrap());
    drop(aggregate);
}

/// Puts the sample rate back and waits for it to take effect
fn restore(device: AudioObject<Device>, original: f64) {
    let listener = device.add_listener(DEVICE_NOMINAL_SAMPLE_RATE).unwrap();
    device
        .set_property(DEVICE_NOMINAL_SAMPLE_RATE, original)
        .unwrap();

    while device.get_property(DEVICE_NOMINAL_SAMPLE_RATE).unwrap() != original {
        listener.block_for_duration(CHANGE_TIMEOUT).unwrap();
    }
}
