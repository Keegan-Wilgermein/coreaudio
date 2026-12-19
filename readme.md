# coreaudio

A safe, idiomatic Rust wrapper around the macOS CoreAudio Hardware Abstraction Layer (HAL).

This crate provides typed access to audio devices, streams, system-level audio objects and Audio Units, with compile-time guarantees around property access permissions and listener support.

## Features

- **Type-safe object model**<br>
`AudioObject<System>`, `AudioObject<Device>`, `AudioObject<Stream>`, `AudioObject<Process>`, `AudioObject<Tap>`, `AudioObject<AudioBox>`, `AudioObject<Clock>`, `AudioObject<Plugin>` and `AudioObject<Control>` expose only the operations valid for each object type.
- **Compile-time property safety**<br>
Properties carry phantom types encoding their value type, owning object, access (`ReadOnly`, `ReadWrite` or `WriteOnly`), and listenability. Attempting to write a read-only property, read a write-only one, or listen to a non-listenable one is a compile error.
- **Property builder methods**<br>
Properties that require an element (channel) or qualifier data expose `.for_element(n)` and `.with_qualifier(value)` builder methods. Forgetting to call them is a compile error.
- **Property listeners**<br>
Subscribe to property changes with `add_listener`, then poll with `latest()`, drain with `all_since_last_check()`, or block with `block_until_change()` / `block_for_duration()`.
- **Stateless listeners**<br>
`add_stateless_listener` only tells you that a property changed, and skips the call to CoreAudio that reads its new value.
- **Callback listeners**<br>
`add_listener_with` hands every change straight to a closure on CoreAudio's notification thread, in order, with nothing blocking a thread to wait for it.
- **Force methods**<br>
`force_set_property`, `force_add_listener`, `force_add_stateless_listener` and `force_add_listener_with` skip the property checks for devices that don't follow the usual conventions.
- **IO Procs**<br>
Register audio render callbacks on devices with `add_io_proc` and control playback with `play()` / `pause()`. Every buffer also carries the cycle's `Time` stamps, with the sample, host, word clock and SMPTE clocks each returned only if the device filled them in.
- **Audio Units**<br>
With the `audio-units` feature, find and run outputs, mixers, effects, instruments and players with `AudioUnit`. It has the same typed property methods and listeners as an `AudioObject`, and takes plain closures for render and MIDI callbacks.
- **Workgroups**<br>
Read a device's or unit's `OSWorkgroup` and `join` your own real-time threads to it.
- **Aggregate devices**<br>
Combine several devices into one with `DeviceAggregateDevice`, or (with the `process-tap` feature) wrap a tap in an aggregate with `AppTapAggregateDevice`. Both can be private to your process or public, and are destroyed when dropped.
- **Processes and taps**<br>
List the processes using CoreAudio, and (with the `process-tap` feature) tap one app's audio before it's mixed, read through an aggregate device like any input.
- **Custom properties**<br>
Read and write the properties a plugin adds to its objects with `get_custom` / `set_custom`. Values are decoded by the type the driver declares into a `CustomValue`: a `String`, a `PropertyList`, or raw bytes.
- **Channel layouts**<br>
Read, write and listen to a device's speaker layout (`DEVICE_PREFERRED_CHANNEL_LAYOUT_OUTPUT`), expand predefined layouts with `layout_for_tag`, and get macOS's names for layouts and speakers.
- **Structured error handling**<br>
All CoreAudio `OSStatus` codes are mapped to a typed `ErrorKind` enum with human-readable four-character-code formatting.
- **Format support**<br>
Enums for audio format IDs (Linear PCM, AAC variants, ALAC, AC3, Opus, MP3, etc.), format flags, sample formats, transport types, and terminal types.

## Cargo features

| Feature | Adds |
|---|---|
| `audio-units` | Audio Units, their properties and their data types. **Unstable**: anything behind it can change in a minor release, so pin the minor version if you use it. |
| `process-tap` | Process taps, and the aggregate devices that read them. Needs macOS 14.2 or later to compile. |

```toml
[dependencies]
coreaudio = { version = "~1.0", features = ["audio-units", "process-tap"] }
```

## Requirements

- macOS (the crate is gated with `#[cfg(target_os = "macos")]`)
- [`objc2-core-audio`](https://crates.io/crates/objc2-core-audio), [`objc2-core-audio-types`](https://crates.io/crates/objc2-core-audio-types) and [`objc2-audio-toolbox`](https://crates.io/crates/objc2-audio-toolbox) for raw FFI bindings
- [`core-foundation`](https://crates.io/crates/core-foundation) for `CFString` handling
- None of those crates' types appear in the public API
- The optional `audio-units` feature adds [`block2`](https://crates.io/crates/block2) for the properties that take a block
- macOS 14.2+ for process objects and taps. The optional `process-tap` feature adds [`objc2`](https://crates.io/crates/objc2) and [`objc2-foundation`](https://crates.io/crates/objc2-foundation) which won't compile on older versions of macOS.

## Quick start

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_NAME};

fn main() -> Result<(), coreaudio::CoreAudioError> {
    let system = AudioObject::<System>::default();
    // Or just `AudioObject::default()`

    // List all output devices
    let devices = system.devices_with_scope(Scope::Output)?;

    for device in &devices {
        let name: String = device.get_property(DEVICE_NAME)?;
        println!("{}", name);
    }

    Ok(())
}
```

## Usage

### Querying device properties

```rust
use coreaudio::{
    AudioObject, System, Scope,
    DEVICE_NAME, DEVICE_UID, DEVICE_NOMINAL_SAMPLE_RATE, DEVICE_IS_ALIVE,
};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

let name: String = device.get_property(DEVICE_NAME)?;
let uid: String = device.get_property(DEVICE_UID)?;
let sample_rate: f64 = device.get_property(DEVICE_NOMINAL_SAMPLE_RATE)?;
let alive: bool = device.get_property(DEVICE_IS_ALIVE)?;

println!("{name} ({uid}) — {sample_rate} Hz, alive: {alive}");
```

### Setting writable properties

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_NOMINAL_SAMPLE_RATE, DEVICE_BUFFER_FRAME_SIZE};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

device.set_property(DEVICE_NOMINAL_SAMPLE_RATE, 48000.0)?;
device.set_property(DEVICE_BUFFER_FRAME_SIZE, 512u32)?;
```

### Listening for property changes

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_NOMINAL_SAMPLE_RATE};
use std::time::Duration;

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

let listener = device.add_listener(DEVICE_NOMINAL_SAMPLE_RATE)?;

// Non-blocking — returns the most recent change, or None
if let Some(new_rate) = listener.latest() {
    println!("Sample rate changed to {new_rate}");
}

// Blocking with timeout
match listener.block_for_duration(Duration::from_secs(5)) {
    Ok(rate) => println!("Changed to {rate}"),
    Err(e) => println!("Timed out or error: {e}"),
}
```

### Listening without reading the value

If you only need to know that something changed, `add_stateless_listener` saves a call to CoreAudio on every change. It's polled like a normal listener, but there's no value to return.

```rust
use coreaudio::{AudioObject, System, SYSTEM_DEVICES};
use std::time::Duration;

let system = AudioObject::<System>::default();
let listener = system.add_stateless_listener(SYSTEM_DEVICES)?;

// Non-blocking: `Some(())` if anything changed since the last call
if listener.latest().is_some() {
    println!("The device list changed");
}

// Non-blocking: how many changes there have been since the last call
println!("{} changes", listener.changes_since_last_check());

// Blocking with timeout
match listener.block_for_duration(Duration::from_secs(5)) {
    Ok(()) => println!("The device list changed"),
    Err(e) => println!("Timed out or error: {e}"),
}
```

### Calling a closure on every change

`add_listener_with` skips the channel: every change is handed straight to a closure, in the order CoreAudio reports it, along with any error reading the new value. The closure runs on CoreAudio's notification thread, so keep it short and hand the value on to wherever the work happens. The returned `CallbackListener` can be moved between threads, and dropping it unregisters the listener.

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_NOMINAL_SAMPLE_RATE};
use std::sync::mpsc;

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

let (tx, rx) = mpsc::channel();
let listener = device.add_listener_with(DEVICE_NOMINAL_SAMPLE_RATE, move |rate| {
    // `rate` is `Result<f64, CoreAudioError>`
    let _ = tx.send(rate);
})?;

// ... later
drop(listener);
```

### Tapping an app's audio

Every process that has used CoreAudio has a process object. A tap has no IO of its own; `AppTapAggregateDevice::with_tap` wraps it in a private aggregate device, which is read with an ordinary IO proc. `with_tap_public` makes the aggregate visible system-wide instead.

```rust
use coreaudio::{
    AppTapAggregateDevice, AudioObject, ProcessTap, Scope, System, TapMute,
    PROCESS_BUNDLE_ID,
};

let system = AudioObject::<System>::default();
let music: Vec<_> = system
    .processes()?
    .into_iter()
    .filter(|process| process.get_property(PROCESS_BUNDLE_ID).is_ok_and(|id| id == "com.apple.Music"))
    .collect();

// Sound goes silent while this is read, and plays normally again once it isn't.
let tap = ProcessTap::stereo_mixdown(&music, "Music tap", TapMute::MutedWhenTapped)?;
let aggregate = AppTapAggregateDevice::with_tap("Music tap", "com.example.music-tap", tap.uid())?;

let mut proc = aggregate.device().add_io_proc(Scope::Input, |buffers| {
    // ... Your code here
})?;
proc.play()?;

// Drop in this order:
// IO Proc
// Aggregate device
// Tap
drop(proc);
drop(aggregate);
drop(tap);
```

`stereo_mixdown` folds everything the processes play into two channels, which on a wide device comes out far quieter than they actually play. `ProcessTap::device_stream(&processes, device_uid, 0, name, mute)` instead taps what they play into one stream of a device, channel for channel at full level, with that stream's channel count and the device's rate.

A private aggregate can only be seen by the creating process, and macOS removes it if that process exits. Tapping needs the user's **System Audio Recording** permission (Privacy & Security). Without it a tap is still created but delivers silence, and a muting tap still mutes, so check the permission first.

### Combining devices into an aggregate

`DeviceAggregateDevice::new` combines several devices into one, so their channels can be read and written through a single IO proc. The first device is the clock source and every other device is drift corrected to it. The aggregate gets a UID that is unique within your process, and is destroyed when it is dropped, so drop it before the devices it contains.

```rust
use coreaudio::{AudioObject, DeviceAggregateDevice, Scope, System};

let system = AudioObject::<System>::default();
let inputs = system.devices_with_scope(Scope::Input)?;

// True to create a device private to the proccess, false for a public device
let aggregate = DeviceAggregateDevice::new("My aggregate", inputs, true)?;

let device = aggregate.device();
```

### Properties that require an element or qualifier

Some properties target a specific channel (element) or need a qualifier value before they can be used. Call `.for_element()` or `.with_qualifier()` to complete the property. Forgetting is a compile error.

Channel names are usually per direction, so read them with `DEVICE_INPUT_ELEMENT_NAME` or `DEVICE_OUTPUT_ELEMENT_NAME`; the global `OBJECT_ELEMENT_NAME` often reads empty on the same device.

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_INPUT_ELEMENT_NAME, MissingElement};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Input)?;

// e.g. "Channel 1" on an iPhone, "Mic/Line 1" on an audio interface
let name: String = device.get_property(DEVICE_INPUT_ELEMENT_NAME.for_element(1))?;
```

```rust
use coreaudio::{
    AudioObject, System, Scope,
    DEVICE_OUTPUT_VOLUME_SCALAR, DEVICE_OUTPUT_MUTE,
    DEVICE_UID, SYSTEM_TRANSLATE_UID_TO_DEVICE,
    MissingElement, MissingQualifier,
};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

// Element-only: read the output volume of channel 1
let volume: f32 = device.get_property(DEVICE_OUTPUT_VOLUME_SCALAR.for_element(1))?;

// Element-only: mute output channel 1
device.set_property(DEVICE_OUTPUT_MUTE.for_element(1), true)?;

// Qualifier: look up a device's ID by its UID
let uid: String = device.get_property(DEVICE_UID)?;
let id: u32 = system.get_property(SYSTEM_TRANSLATE_UID_TO_DEVICE.with_qualifier(uid))?;
```

### Bypassing the property checks

The typed `get_property`, `set_property` and `add_listener` refuse properties the crate marks as unsupported. The markers describe what was tested, though some devices don't follow the usual conventions. The `force_` methods skip the checks and leave it to you to know the property behaves.

- `force_set_property` skips the writable, element, qualifier and object-kind checks. It is `unsafe`, because a bad write can change a device in ways the crate can't predict.
- `force_add_listener`, `force_add_stateless_listener` and `force_add_listener_with` skip the `Listenable`, element, qualifier, and object-kind checks.

`force_add_listener` and `force_add_listener_with` read the property with no qualifier data, so a property that needs a qualifier fails to read. `force_add_stateless_listener` never reads it, so it doesn't have that problem. `force_add_listener_with` hands that error to your closure, so use it when you aren't sure the property works.

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_CAN_BE_DEFAULT, DEVICE_OUTPUT_VOLUME_SCALAR};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

// `DEVICE_CAN_BE_DEFAULT` is not marked `Listenable`, so `add_listener` won't take it.
let listener = unsafe { device.force_add_listener_with(DEVICE_CAN_BE_DEFAULT, |value| {
    // `value` is `Result<bool, CoreAudioError>`
    println!("{value:?}");
})}?;

// Writes the main element without going through `.for_element()`.
unsafe { device.force_set_property(DEVICE_OUTPUT_VOLUME_SCALAR, 0.5)?; }
```

### Custom properties

A HAL plug-in can add properties of its own. The crate has no constants for these, so `OBJECT_CUSTOM_PROPERTY_INFO_LIST` lists them instead. Each `CustomPropertyInfo` gives the property's selector, and the data types of its value and qualifier.

Pass it to `get_custom` to read the property. The value comes back as a `CustomValue`, decoded by the data type the property declares:

| Declared type | `CustomValue` |
|---|---|
| `CFString` | `String(String)` |
| `CFPropertyList` | `PropertyList(PropertyList)`: a string, integer, float, bool, data, date, array or dictionary |
| Anything else, such as raw data (`'raww'`) | `Raw(Vec<u8>)`: the bytes as the driver sent them |

```rust
use coreaudio::{AudioObject, Scope, System, OBJECT_CUSTOM_PROPERTY_INFO_LIST};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

for info in device.get_property(OBJECT_CUSTOM_PROPERTY_INFO_LIST)? {
    match device.get_custom(info, Scope::Global, 0, None) {
        Ok(value) => println!("'{}': {value:?}", info.four_char_code()),
        Err(e) => println!("'{}' couldn't be read: {e}", info.four_char_code()),
    }
}
```

The info list doesn't say which scope or element a property is on, so `get_custom` takes both. Most drivers use `Scope::Global` and element `0`, but nothing stops one from using input, output, or a channel.

`set_custom` writes a value, `get_custom_data_size` returns the size of the data, and `translate_custom` passes a value in and reads the converted result back. A qualifier is also a `CustomValue`, passed as `Some(...)`, or `None` if the property doesn't take one.

`add_custom_listener_with` works like `add_listener_with`. It calls a closure with every new value, decoded the same way as `get_custom`, and dropping the returned `CustomCallbackListener` unregisters it. It reads each change without a qualifier, so properties that require a `CFString` or `CFPropertyList` qualifier are refused. Plugins don't have to send notifications for their custom properties, so some never fire.

```rust
let listener = device.add_custom_listener_with(info, Scope::Global, 0, |value: Result<CustomValue, CoreAudioError>| {
    println!("{value:?}");
})?;
```

```rust
use coreaudio::{CustomValue, PropertyList, Scope};

device.set_custom(
    info,
    Scope::Global,
    0,
    None,
    CustomValue::PropertyList(PropertyList::Integer(1)),
)?;
```

Values and qualifiers are checked against the declared types before anything reaches CoreAudio, and a mismatch returns `ErrorKind::BadCustomData`. CoreAudio treats `CFString` and `CFPropertyList` data as a pointer to an object, so the check stops it following stray bytes as one. The rules:

- **`CFString`:** takes a `CustomValue::String`.
- **`CFPropertyList`:** takes a `CustomValue::PropertyList`, or a `CustomValue::String`, since a string is a property list too.
- **Any other type:** takes `CustomValue::Raw`.
- **Required qualifiers:** a property that declares a `CFString` or `CFPropertyList` qualifier must be given one.

### Working with streams

```rust
use coreaudio::{AudioObject, System, Scope, STREAM_VIRTUAL_FORMAT, STREAM_NAME};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;
let streams = device.streams_with_scope(Scope::Output)?;

for stream in &streams {
    let name: String = stream.get_property(STREAM_NAME)?;
    let format = stream.get_property(STREAM_VIRTUAL_FORMAT)?;
    println!(
        "{name}: {:?}, {} Hz, {} ch",
        format.format_id(),
        format.sample_rate(),
        format.channels_per_frame(),
    );
}
```

### Registering an IO proc (audio callback)

```rust
use coreaudio::{AudioObject, System, Scope};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

let mut io_proc = device.add_io_proc(Scope::Output, |buffers| {
    for buffer in buffers {
        buffer.data.fill(0.0); // silence
    }
})?;

io_proc.play()?;
// ... Do something ...
io_proc.pause()?;
io_proc.remove();
```

A proc is created stopped, so nothing is delivered until `play()` is called.

Each buffer also carries the time stamps for its I/O cycle. A clock the device didn't fill in is `None`, so a zero is never mistaken for a real time:

```rust
let mut io_proc = device.add_io_proc(Scope::Input, |buffers| {
    for buffer in buffers {
        let now = buffer.get_now_time();

        if let (Some(sample), Some(host)) = (now.sample_time(), now.host_time()) {
            println!("{} channels, sample {sample}, host {host}", buffer.get_channels());
        }
    }
})?;
```

### Available buffer sizes and sample rates

```rust
use coreaudio::{DEVICE_BUFFER_FRAME_SIZE_RANGE, DEVICE_AVAILABLE_SAMPLE_RATES};

let buffer_range = device.get_property(DEVICE_BUFFER_FRAME_SIZE_RANGE)?;
println!("Valid buffer sizes: {:?}", buffer_range.valid_sizes());

let sample_rates = device.get_property(DEVICE_AVAILABLE_SAMPLE_RATES)?;
println!("Valid sample rates: {:?}", sample_rates.valid_rates());
```

### Looking up a value

Some properties convert a value that you give them. Read them with `translate`. The ones that look up a name or an object take a `ValueTranslation`, which can be made from the input with `into()`. The result holds both the input and the output, and `output()` is `None` if CoreAudio didn't find anything.

```rust
use coreaudio::{
    AudioObject, System, Scope, SYSTEM_DEVICE_FOR_UID,
    DEVICE_OUTPUT_DATA_SOURCE, DEVICE_OUTPUT_DATA_SOURCE_NAME, MissingElement,
};

let system = AudioObject::<System>::default();
let device = system.current_device(Scope::Output)?;

// e.g. "MacBook Air Speakers". Virtual devices don't usually have data sources
let source = device.get_property(DEVICE_OUTPUT_DATA_SOURCE.for_element(0))?;
let name = device.translate(DEVICE_OUTPUT_DATA_SOURCE_NAME.for_element(0), source.into())?;
println!("{:?}", name.output());

// Find a device by its UID
let found = system.translate(SYSTEM_DEVICE_FOR_UID, "BuiltInSpeakerDevice".to_string().into())?;
println!("{:?}", found.output());
```

### Boxes, clocks, plug-ins and controls

The system object lists every box, clock device, plug-in and transport manager. Boxes and plug-ins list their own devices and clocks, and devices and clocks list their controls.

```rust
use coreaudio::{AudioObject, System, Scope, PLUGIN_BUNDLE_ID, CONTROL_SCOPE};

let system = AudioObject::<System>::default();

for plugin in system.plugins()? {
    // Not every plug-in lists its devices
    let devices = plugin.devices().unwrap_or_default();
    println!("{}: {} devices", plugin.get_property(PLUGIN_BUNDLE_ID)?, devices.len());
}

for control in system.current_device(Scope::Output)?.controls()? {
    println!("{}: {:?}", control.id(), control.get_property(CONTROL_SCOPE)?);
}
```

### Running an Audio Unit

This needs the `audio-units` feature.

An `AudioUnit` is made from a `ComponentDescription`, or from an `AudioComponent` found with `AudioComponent::find`. Its properties are the constants made for `Unit`, and it's stopped and disposed of when it's dropped.

```rust
use coreaudio::{
    AudioUnit, ComponentDescription, MissingElement, Time, UnitPreset, UnitRenderCallback,
    UNIT_FACTORY_PRESETS, UNIT_INPUT_SET_RENDER_CALLBACK, UNIT_PRESENT_PRESET,
};

// Apple's AUMatrixReverb
let mut reverb = AudioUnit::new(ComponentDescription::new(*b"aufx", *b"mrev", *b"appl"))?;

for preset in reverb.get_property(UNIT_FACTORY_PRESETS)? {
    println!("{}: {:?}", preset.number, preset.name);
}
reverb.set_property(UNIT_PRESENT_PRESET, UnitPreset { number: 3, name: None })?;

// Provides the audio that goes into bus 0
reverb.set_property(
    UNIT_INPUT_SET_RENDER_CALLBACK.for_element(0),
    UnitRenderCallback::new(|render| {
        for buffer in 0..render.buffer_count() {
            render.samples(buffer).fill(0.0);
        }
    }),
)?;

reverb.initialize()?;

// Renders 512 frames from bus 0 without playing them
let mut output = vec![Vec::new(); 2];
reverb.render(0, Time::from_sample_time(0.0), 512, &mut output)?;
```

Output units, such as `ComponentDescription::HAL_OUTPUT`, play what they render once you call `start()`. Render callbacks run on the audio thread, so they shouldn't allocate, lock or block.

A unit keeps whatever you give it, such as callbacks, files and buffers, alive for as long as CoreAudio may use it.

### Scheduling files and buffers

This needs the `audio-units` feature.

```rust
use coreaudio::{
    AudioFile, AudioUnit, ComponentDescription, ScheduledFileRegion, Time,
    FILE_PLAYER_FILE_IDS, FILE_PLAYER_FILE_REGION, FILE_PLAYER_PRIME,
    SCHEDULED_PLAYER_START_TIME_STAMP,
};

let file = AudioFile::open("/System/Library/Sounds/Ping.aiff")?;
let mut player = AudioUnit::new(ComponentDescription::new(*b"augn", *b"afpl", *b"appl"))?;
player.initialize()?;

player.set_property(FILE_PLAYER_FILE_IDS, vec![file.clone()])?;
let frames = file.frames()? as u32;
player.set_property(FILE_PLAYER_FILE_REGION, ScheduledFileRegion::new(file, frames))?;
player.set_property(FILE_PLAYER_PRIME, 0)?;

// Start with the next render
player.set_property(SCHEDULED_PLAYER_START_TIME_STAMP, Time::from_sample_time(-1.0))?;

let mut output = vec![Vec::new(); 2];
player.render(0, Time::from_sample_time(0.0), 512, &mut output)?;
```

### Joining a device's workgroup

If you render on threads of your own, join them to the device's workgroup so macOS schedules them with its audio thread. The thread leaves again when the closure returns.

```rust
use coreaudio::{AudioObject, System, Scope, DEVICE_IO_THREAD_OS_WORKGROUP};

let system = AudioObject::<System>::default();
let workgroup = system.current_device(Scope::Output)?.get_property(DEVICE_IO_THREAD_OS_WORKGROUP)?;

std::thread::spawn(move || {
    workgroup.join(|| {
        // ... Render here
    })
});
```

## Property reference

Properties marked **element** require `.for_element(channel)` before use.  
Properties marked **qualifier** require `.with_qualifier(value)` before use.  
Properties marked **translate** convert a value you give them. Read them with `translate`, not `get_property`.  
Properties marked **deprecated** are deprecated by CoreAudio, and may not work on newer devices.

Properties whose access is **Write** can only be set. Use `add_stateless_listener` to listen to one that sends notifications.

Device properties named `DEVICE_INPUT_*` or `DEVICE_OUTPUT_*` read the input or output side of the device, and `DEVICE_PLAY_THRU_*` read its play-through side. The rest are global, except `DEVICE_PROCESS_MUTE` and the `DEVICE_VOICE_ACTIVITY_DETECTION_*` properties, which are input scoped. Many devices only implement a control on one side, so if the global property fails, try the scoped one.

### Object properties (all object types)

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `OBJECT_BASE_CLASS` | `u32` | Read | Yes | — |
| `OBJECT_CLASS` | `u32` | Read | Yes | — |
| `OBJECT_OWNER` | `u32` | Read | Yes | — |
| `OBJECT_MODEL_NAME` | `String` | Read | No | — |
| `OBJECT_MANUFACTURER` | `String` | Read | Yes | — |
| `OBJECT_CREATOR` | `String` | Read | Yes | — |
| `OBJECT_ELEMENT_NAME` | `String` | Read/Write | Yes | element |
| `OBJECT_ELEMENT_CATEGORY_NAME` | `String` | Read | No | element |
| `OBJECT_ELEMENT_NUMBER_NAME` | `String` | Read | No | element |
| `OBJECT_OWNED_OBJECTS` | `Vec<u32>` | Read | Yes | qualifier: `Vec<u32>` |
| `OBJECT_NAME` | `String` | Read | Yes | — |
| `OBJECT_IDENTIFY` | `bool` | Read/Write | Yes | — |
| `OBJECT_SERIAL_NUMBER` | `String` | Read | No | — |
| `OBJECT_FIRMWARE_VERSION` | `String` | Read | No | — |
| `OBJECT_CUSTOM_PROPERTY_INFO_LIST` | `Vec<CustomPropertyInfo>` | Read | Yes | — |
| `OBJECT_LISTENER_ADDED` | `PropertyAddress` | Read | No | — |
| `OBJECT_LISTENER_REMOVED` | `PropertyAddress` | Read | No | — |

### Device properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `DEVICE_NAME` | `String` | Read | Yes | — |
| `DEVICE_UID` | `String` | Read | Yes | — |
| `DEVICE_MODEL_UID` | `String` | Read | Yes | — |
| `DEVICE_CONFIGURATION_APPLICATION` | `String` | Read | Yes | — |
| `DEVICE_TRANSPORT_TYPE` | `TransportType` | Read | Yes | — |
| `DEVICE_IS_ALIVE` | `bool` | Read | Yes | — |
| `DEVICE_IS_RUNNING` | `bool` | Read | Yes | — |
| `DEVICE_IS_RUNNING_SOMEWHERE` | `bool` | Read | Yes | — |
| `DEVICE_IS_HIDDEN` | `bool` | Read | Yes | — |
| `DEVICE_CAN_BE_DEFAULT` | `bool` | Read | No | — |
| `DEVICE_INPUT_CAN_BE_DEFAULT` | `bool` | Read | No | — |
| `DEVICE_OUTPUT_CAN_BE_DEFAULT` | `bool` | Read | No | — |
| `DEVICE_CAN_BE_DEFAULT_SYSTEM` | `bool` | Read | No | — |
| `DEVICE_NOMINAL_SAMPLE_RATE` | `f64` | Read/Write | Yes | — |
| `DEVICE_ACTUAL_SAMPLE_RATE` | `f64` | Read | Yes | — |
| `DEVICE_AVAILABLE_SAMPLE_RATES` | `Vec<SampleRateRange>` | Read | Yes | — |
| `DEVICE_BUFFER_FRAME_SIZE` | `u32` | Read/Write | Yes | — |
| `DEVICE_BUFFER_FRAME_SIZE_RANGE` | `BufferFrameSizeRange` | Read | Yes | — |
| `DEVICE_USES_VARIABLE_BUFFER_FRAME_SIZES` | `u32` | Read | No | — |
| `DEVICE_INPUT_LATENCY` | `u32` | Read | Yes | — |
| `DEVICE_OUTPUT_LATENCY` | `u32` | Read | Yes | — |
| `DEVICE_SAFETY_OFFSET_INPUT` | `u32` | Read | No | — |
| `DEVICE_SAFETY_OFFSET_OUTPUT` | `u32` | Read | No | — |
| `DEVICE_CLOCK_DOMAIN` | `u32` | Read | Yes | — |
| `DEVICE_HOG_MODE` | `HogMode` | Read/Write | Yes | — |
| `DEVICE_RELATED_DEVICES` | `Vec<u32>` | Read | Yes | — |
| `DEVICE_PREFERRED_CHANNELS_FOR_STEREO` | `ChannelPair` | Read/Write | No | — |
| `DEVICE_INPUT_PREFERRED_CHANNELS_FOR_STEREO` | `ChannelPair` | Read/Write | No | — |
| `DEVICE_OUTPUT_PREFERRED_CHANNELS_FOR_STEREO` | `ChannelPair` | Read/Write | No | — |
| `DEVICE_PREFERRED_CHANNEL_LAYOUT_INPUT` | `ChannelLayout` | Read/Write | Yes | — |
| `DEVICE_PREFERRED_CHANNEL_LAYOUT_OUTPUT` | `ChannelLayout` | Read/Write | Yes | — |
| `DEVICE_INPUT_STREAM_CONFIGURATION` | `Vec<u32>` | Read | Yes | — |
| `DEVICE_OUTPUT_STREAM_CONFIGURATION` | `Vec<u32>` | Read | Yes | — |
| `DEVICE_PROCESSOR_OVERLOAD` | `u32` | Read | Yes | — |
| `DEVICE_IO_STOPPED_ABNORMALLY` | `u32` | Read | Yes | — |
| `DEVICE_IO_CYCLE_USAGE` | `f32` | Read/Write | Yes | — |
| `DEVICE_CLOCK_SOURCE` | `u32` | Read/Write | Yes | — |
| `DEVICE_CLOCK_SOURCES` | `Vec<u32>` | Read | Yes | — |
| `DEVICE_CLOCK_SOURCE_NAME` | `ValueTranslation<u32, String>` | Read | No | translate |
| `DEVICE_CLOCK_SOURCE_KIND` | `ValueTranslation<u32, u32>` | Read | No | translate |
| `DEVICE_PLAY_THRU_DESTINATION` | `u32` | Read/Write | Yes | — |
| `DEVICE_PLAY_THRU_DESTINATIONS` | `Vec<u32>` | Read | No | — |
| `DEVICE_PLAY_THRU_DESTINATION_NAME` | `ValueTranslation<u32, String>` | Read | No | translate |
| `DEVICE_PLAY_THRU` | `bool` | Read/Write | Yes | element |
| `DEVICE_PLAY_THRU_SOLO` | `bool` | Read/Write | Yes | element |
| `DEVICE_PLAY_THRU_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_PLAY_THRU_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_PLAY_THRU_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_PLAY_THRU_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_PLAY_THRU_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_PLAY_THRU_STEREO_PAN` | `f32` | Read/Write | Yes | element |
| `DEVICE_PLAY_THRU_STEREO_PAN_CHANNELS` | `ChannelPair` | Read | No | element |
| `DEVICE_INPUT_ELEMENT_NAME` | `String` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_ELEMENT_NAME` | `String` | Read/Write | Yes | element |
| `DEVICE_INPUT_ELEMENT_CATEGORY_NAME` | `String` | Read | No | element |
| `DEVICE_OUTPUT_ELEMENT_CATEGORY_NAME` | `String` | Read | No | element |
| `DEVICE_INPUT_ELEMENT_NUMBER_NAME` | `String` | Read | No | element |
| `DEVICE_OUTPUT_ELEMENT_NUMBER_NAME` | `String` | Read | No | element |
| `DEVICE_GLOBAL_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_INPUT_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_INPUT_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_OUTPUT_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_INPUT_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_INPUT_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_OUTPUT_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_INPUT_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_OUTPUT_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_SUB_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_SUB_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_SUB_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_SUB_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_SUB_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_OUTPUT_SUB_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_SUB_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_OUTPUT_SUB_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_SUB_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_OUTPUT_SUB_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_STEREO_PAN` | `f32` | Read/Write | Yes | element |
| `DEVICE_INPUT_STEREO_PAN` | `f32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_STEREO_PAN` | `f32` | Read/Write | Yes | element |
| `DEVICE_STEREO_PAN_CHANNELS` | `ChannelPair` | Read | No | element |
| `DEVICE_INPUT_STEREO_PAN_CHANNELS` | `ChannelPair` | Read | No | element |
| `DEVICE_OUTPUT_STEREO_PAN_CHANNELS` | `ChannelPair` | Read | No | element |
| `DEVICE_GLOBAL_MUTE` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_MUTE` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_MUTE` | `bool` | Read/Write | Yes | element |
| `DEVICE_SUB_MUTE` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_SUB_MUTE` | `bool` | Read/Write | Yes | element |
| `DEVICE_SOLO` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_SOLO` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_SOLO` | `bool` | Read/Write | Yes | element |
| `DEVICE_PHANTOM_POWER` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_PHANTOM_POWER` | `bool` | Read/Write | Yes | element |
| `DEVICE_PHASE_INVERT` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_PHASE_INVERT` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_PHASE_INVERT` | `bool` | Read/Write | Yes | element |
| `DEVICE_CLIP_LIGHT` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_CLIP_LIGHT` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_CLIP_LIGHT` | `bool` | Read/Write | Yes | element |
| `DEVICE_TALKBACK` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_TALKBACK` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_TALKBACK` | `bool` | Read/Write | Yes | element |
| `DEVICE_LISTENBACK` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_LISTENBACK` | `bool` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_LISTENBACK` | `bool` | Read/Write | Yes | element |
| `DEVICE_JACK_IS_CONNECTED` | `bool` | Read | Yes | element |
| `DEVICE_INPUT_JACK_IS_CONNECTED` | `bool` | Read | Yes | element |
| `DEVICE_OUTPUT_JACK_IS_CONNECTED` | `bool` | Read | Yes | element |
| `DEVICE_DATA_SOURCE` | `u32` | Read/Write | Yes | element |
| `DEVICE_INPUT_DATA_SOURCE` | `u32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_DATA_SOURCE` | `u32` | Read/Write | Yes | element |
| `DEVICE_DATA_SOURCES` | `Vec<u32>` | Read | No | element |
| `DEVICE_INPUT_DATA_SOURCES` | `Vec<u32>` | Read | No | element |
| `DEVICE_OUTPUT_DATA_SOURCES` | `Vec<u32>` | Read | No | element |
| `DEVICE_DATA_SOURCE_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_INPUT_DATA_SOURCE_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_OUTPUT_DATA_SOURCE_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_DATA_SOURCE_KIND` | `ValueTranslation<u32, u32>` | Read | No | element, translate |
| `DEVICE_INPUT_DATA_SOURCE_KIND` | `ValueTranslation<u32, u32>` | Read | No | element, translate |
| `DEVICE_OUTPUT_DATA_SOURCE_KIND` | `ValueTranslation<u32, u32>` | Read | No | element, translate |
| `DEVICE_CHANNEL_NOMINAL_LINE_LEVEL` | `u32` | Read/Write | Yes | element |
| `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL` | `u32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL` | `u32` | Read/Write | Yes | element |
| `DEVICE_CHANNEL_NOMINAL_LINE_LEVELS` | `Vec<u32>` | Read | No | element |
| `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVELS` | `Vec<u32>` | Read | No | element |
| `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVELS` | `Vec<u32>` | Read | No | element |
| `DEVICE_CHANNEL_NOMINAL_LINE_LEVEL_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_HIGH_PASS_FILTER_SETTING` | `u32` | Read/Write | Yes | element |
| `DEVICE_INPUT_HIGH_PASS_FILTER_SETTING` | `u32` | Read/Write | Yes | element |
| `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING` | `u32` | Read/Write | Yes | element |
| `DEVICE_HIGH_PASS_FILTER_SETTINGS` | `Vec<u32>` | Read | No | element |
| `DEVICE_INPUT_HIGH_PASS_FILTER_SETTINGS` | `Vec<u32>` | Read | No | element |
| `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTINGS` | `Vec<u32>` | Read | No | element |
| `DEVICE_HIGH_PASS_FILTER_SETTING_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME` | `ValueTranslation<u32, String>` | Read | No | element, translate |
| `DEVICE_ICON` | `PathBuf` | Read | No | — |
| `DEVICE_CONTROL_LIST` | `Vec<u32>` | Read | Yes | — |
| `DEVICE_PLUGIN` | `i32` | Read | Yes | — |
| `DEVICE_HAS_CHANGED` | `u32` | Read | Yes | — |
| `DEVICE_CLOCK_DEVICE` | `String` | Read | Yes | — |
| `DEVICE_WANTS_CONTROLS_RESTORED` | `bool` | Read | No | — |
| `DEVICE_WANTS_STREAM_FORMATS_RESTORED` | `bool` | Read | No | — |
| `DEVICE_ZERO_TIME_STAMP_PERIOD` | `u32` | Read | No | — |
| `DEVICE_CLOCK_ALGORITHM` | `ClockAlgorithm` | Read | No | — |
| `DEVICE_CLOCK_IS_STABLE` | `bool` | Read | No | — |
| `DEVICE_PROCESS_MUTE` | `bool` | Read/Write | Yes | — |
| `DEVICE_VOICE_ACTIVITY_DETECTION_ENABLE` | `bool` | Read/Write | Yes | — |
| `DEVICE_VOICE_ACTIVITY_DETECTION_STATE` | `bool` | Read | Yes | — |
| `DEVICE_INPUT_OWNED_OBJECTS` | `Vec<u32>` | Read | Yes | qualifier: `Vec<u32>` |
| `DEVICE_OUTPUT_OWNED_OBJECTS` | `Vec<u32>` | Read | Yes | qualifier: `Vec<u32>` |
| `DEVICE_STREAMS` | `Vec<u32>` | Read | Yes | — |
| `DEVICE_PREFERRED_CHANNEL_LAYOUT` | `ChannelLayout` | Read/Write | Yes | — |
| `DEVICE_INPUT_IO_PROC_STREAM_USAGE` | `IOProcStreamUsage` | Read/Write | No | translate |
| `DEVICE_OUTPUT_IO_PROC_STREAM_USAGE` | `IOProcStreamUsage` | Read/Write | No | translate |
| `DEVICE_IO_THREAD_OS_WORKGROUP` | `OSWorkgroup` | Read | No | — |
| `DEVICE_GLOBAL_PROCESS_MUTE` | `bool` | Read/Write | Yes | — |
| `DEVICE_OUTPUT_PROCESS_MUTE` | `bool` | Read/Write | Yes | — |
| `DEVICE_GLOBAL_VOICE_ACTIVITY_DETECTION_ENABLE` | `bool` | Read/Write | Yes | — |
| `DEVICE_GLOBAL_VOICE_ACTIVITY_DETECTION_STATE` | `bool` | Read | Yes | — |
| `DEVICE_INPUT_SUGGESTED_REFERENCE_DEVICE` | `String` | Read/Write | Yes | — |
| `DEVICE_INPUT_VIRTUAL_MAIN_VOLUME` | `f32` | Read/Write | Yes | — |
| `DEVICE_OUTPUT_VIRTUAL_MAIN_VOLUME` | `f32` | Read/Write | Yes | — |
| `DEVICE_INPUT_VIRTUAL_MAIN_BALANCE` | `f32` | Read/Write | Yes | — |
| `DEVICE_OUTPUT_VIRTUAL_MAIN_BALANCE` | `f32` | Read/Write | Yes | — |
| `DEVICE_OUTPUT_PHANTOM_POWER` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_SUB_VOLUME_SCALAR` | `f32` | Read/Write | Yes | element |
| `DEVICE_INPUT_SUB_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | element |
| `DEVICE_INPUT_SUB_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | element |
| `DEVICE_INPUT_SUB_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | element, translate |
| `DEVICE_INPUT_SUB_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | element, translate |
| `DEVICE_INPUT_SUB_MUTE` | `bool` | Read/Write | Yes | element |
| `DEVICE_INPUT_VOLUME_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | element, deprecated |
| `DEVICE_OUTPUT_VOLUME_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | element, deprecated |
| `DEVICE_PLAY_THRU_VOLUME_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | element, deprecated |
| `DEVICE_INPUT_SUB_VOLUME_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | element, deprecated |
| `DEVICE_OUTPUT_SUB_VOLUME_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | element, deprecated |
| `DEVICE_DRIVER_SHOULD_OWN_ISUB` | `bool` | Read/Write | Yes | deprecated |
| `DEVICE_NAME_C_STRING` | `String` | Read | No | deprecated |
| `DEVICE_MANUFACTURER_C_STRING` | `String` | Read | No | deprecated |
| `DEVICE_INPUT_REGISTER_BUFFER_LIST` | `RegisteredBufferList` | Read/Write | No | deprecated |
| `DEVICE_OUTPUT_REGISTER_BUFFER_LIST` | `RegisteredBufferList` | Read/Write | No | deprecated |
| `DEVICE_INPUT_BUFFER_SIZE` | `u32` | Read/Write | Yes | element, deprecated |
| `DEVICE_OUTPUT_BUFFER_SIZE` | `u32` | Read/Write | Yes | element, deprecated |
| `DEVICE_INPUT_BUFFER_SIZE_RANGE` | `BufferByteSizeRange` | Read | No | element, deprecated |
| `DEVICE_OUTPUT_BUFFER_SIZE_RANGE` | `BufferByteSizeRange` | Read | No | element, deprecated |
| `DEVICE_INPUT_CHANNEL_NAME_C_STRING` | `String` | Read/Write | Yes | element, deprecated |
| `DEVICE_OUTPUT_CHANNEL_NAME_C_STRING` | `String` | Read/Write | Yes | element, deprecated |
| `DEVICE_INPUT_CHANNEL_CATEGORY_NAME_C_STRING` | `String` | Read | No | element, deprecated |
| `DEVICE_OUTPUT_CHANNEL_CATEGORY_NAME_C_STRING` | `String` | Read | No | element, deprecated |
| `DEVICE_INPUT_CHANNEL_NUMBER_NAME_C_STRING` | `String` | Read | No | element, deprecated |
| `DEVICE_OUTPUT_CHANNEL_NUMBER_NAME_C_STRING` | `String` | Read | No | element, deprecated |
| `DEVICE_SUPPORTS_MIXING` | `bool` | Read | Yes | deprecated |
| `DEVICE_INPUT_STREAM_FORMAT` | `StreamDescription` | Read/Write | Yes | element, deprecated |
| `DEVICE_OUTPUT_STREAM_FORMAT` | `StreamDescription` | Read/Write | Yes | element, deprecated |
| `DEVICE_INPUT_STREAM_FORMATS` | `Vec<StreamDescription>` | Read | Yes | element, deprecated |
| `DEVICE_OUTPUT_STREAM_FORMATS` | `Vec<StreamDescription>` | Read | Yes | element, deprecated |
| `DEVICE_INPUT_STREAM_FORMAT_SUPPORTED` | `StreamDescription` | Read | No | element, translate, deprecated |
| `DEVICE_OUTPUT_STREAM_FORMAT_SUPPORTED` | `StreamDescription` | Read | No | element, translate, deprecated |
| `DEVICE_INPUT_STREAM_FORMAT_MATCH` | `StreamDescription` | Read | No | element, translate, deprecated |
| `DEVICE_OUTPUT_STREAM_FORMAT_MATCH` | `StreamDescription` | Read | No | element, translate, deprecated |
| `DEVICE_INPUT_DATA_SOURCE_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | element, translate, deprecated |
| `DEVICE_OUTPUT_DATA_SOURCE_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | element, translate, deprecated |
| `DEVICE_CLOCK_SOURCE_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | translate, deprecated |
| `DEVICE_PLAY_THRU_DESTINATION_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | translate, deprecated |
| `DEVICE_INPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | element, translate, deprecated |
| `DEVICE_OUTPUT_CHANNEL_NOMINAL_LINE_LEVEL_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | element, translate, deprecated |
| `DEVICE_INPUT_HIGH_PASS_FILTER_SETTING_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | element, translate, deprecated |
| `DEVICE_OUTPUT_HIGH_PASS_FILTER_SETTING_NAME_C_STRING` | `ValueTranslation<u32, String>` | Read | No | element, translate, deprecated |

### Aggregate and end point device properties

These are read from an `AudioObject<Device>`. The `AGGREGATE_*` properties only work on aggregate devices, such as the one `DeviceAggregateDevice::device()` returns, and the `END_POINT_*` properties only on end point devices.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `AGGREGATE_FULL_SUB_DEVICE_LIST` | `Vec<String>` | Read/Write | Yes | — |
| `AGGREGATE_ACTIVE_SUB_DEVICE_LIST` | `Vec<u32>` | Read | Yes | — |
| `AGGREGATE_MAIN_SUB_DEVICE` | `String` | Read/Write | Yes | — |
| `AGGREGATE_CLOCK_DEVICE` | `String` | Read/Write | Yes | — |
| `AGGREGATE_TAP_LIST` | `Vec<String>` | Read/Write | Yes | — |
| `AGGREGATE_SUB_TAP_LIST` | `Vec<u32>` | Read | Yes | — |
| `END_POINT_LIST` | `Vec<u32>` | Read | Yes | — |
| `END_POINT_IS_PRIVATE` | `i32` | Read | No | — |
| `AGGREGATE_COMPOSITION` | `PropertyList` | Read/Write | Yes | — |
| `END_POINT_COMPOSITION` | `PropertyList` | Read | Yes | — |

### Stream properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `STREAM_NAME` | `String` | Read | Yes | — |
| `STREAM_IS_ACTIVE` | `bool` | Read/Write | Yes | — |
| `STREAM_DIRECTION` | `Scope` | Read | Yes | — |
| `STREAM_LATENCY` | `u32` | Read | Yes | — |
| `STREAM_VIRTUAL_FORMAT` | `StreamDescription` | Read/Write | Yes | — |
| `STREAM_PHYSICAL_FORMAT` | `StreamDescription` | Read/Write | Yes | — |
| `STREAM_AVAILABLE_VIRTUAL_FORMATS` | `Vec<StreamRangedDescription>` | Read | Yes | — |
| `STREAM_AVAILABLE_PHYSICAL_FORMATS` | `Vec<StreamRangedDescription>` | Read | Yes | — |
| `TERMINAL_TYPE` | `TerminalType` | Read | Yes | — |
| `STARTING_CHANNEL` | `u32` | Read | Yes | — |
| `STREAM_PHYSICAL_FORMATS` | `Vec<StreamDescription>` | Read | Yes | deprecated |
| `STREAM_PHYSICAL_FORMAT_SUPPORTED` | `StreamDescription` | Read | No | translate, deprecated |
| `STREAM_PHYSICAL_FORMAT_MATCH` | `StreamDescription` | Read | No | translate, deprecated |

### System properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `SYSTEM_NAME` | `String` | Read | No | — |
| `SYSTEM_DEVICES` | `Vec<u32>` | Read | Yes | — |
| `SYSTEM_DEFAULT_INPUT` | `u32` | Read/Write | Yes | — |
| `SYSTEM_DEFAULT_OUTPUT` | `u32` | Read/Write | Yes | — |
| `SYSTEM_IS_INITING_OR_EXITING` | `bool` | Read | No | — |
| `SYSTEM_SLEEPING_IS_ALLOWED` | `bool` | Read/Write | Yes | — |
| `SYSTEM_UNLOADING_IS_ALLOWED` | `bool` | Read/Write | No | — |
| `SYSTEM_HOG_MODE_IS_ALLOWED` | `bool` | Read/Write | No | — |
| `SYSTEM_MIX_STEREO_TO_MONO` | `bool` | Read/Write | No | — |
| `SYSTEM_POWER_HINT` | `PowerHint` | Read/Write | No | — |
| `SYSTEM_PROCESS_IS_AUDIBLE` | `bool` | Read/Write | Yes | — |
| `SYSTEM_PROCESS_IS_MASTER` | `bool` | Read | No | deprecated |
| `SYSTEM_USER_SESSION_IS_ACTIVE_OR_HEADLESS` | `bool` | Read | Yes | — |
| `SYSTEM_USER_ID_CHANGED` | `u32` | Write | Yes | — |
| `SYSTEM_SERVICE_RESTARTED` | `u32` | Read | Yes | — |
| `SYSTEM_DEFAULT_SYSTEM_OUTPUT` | `u32` | Read/Write | Yes | — |
| `SYSTEM_BOX_LIST` | `Vec<u32>` | Read | Yes | — |
| `SYSTEM_CLOCK_DEVICE_LIST` | `Vec<u32>` | Read | Yes | — |
| `SYSTEM_PLUGIN_LIST` | `Vec<u32>` | Read | Yes | — |
| `SYSTEM_TAP_LIST` | `Vec<u32>` | Read | Yes | — |
| `SYSTEM_PROCESS_OBJECT_LIST` | `Vec<u32>` | Read | Yes | — |
| `SYSTEM_TRANSPORT_MANAGER_LIST` | `Vec<u32>` | Read | No | — |
| `SYSTEM_TRANSLATE_UID_TO_DEVICE` | `u32` | Read | No | qualifier: `String` |
| `SYSTEM_TRANSLATE_UID_TO_BOX` | `u32` | Read | No | qualifier: `String` |
| `SYSTEM_TRANSLATE_UID_TO_CLOCK_DEVICE` | `u32` | Read | No | qualifier: `String` |
| `SYSTEM_TRANSLATE_BUNDLE_ID_TO_PLUGIN` | `u32` | Read | No | qualifier: `String` |
| `SYSTEM_TRANSLATE_BUNDLE_ID_TO_TRANSPORT_MANAGER` | `u32` | Read | No | qualifier: `String` |
| `SYSTEM_TRANSLATE_UID_TO_TAP` | `u32` | Read | No | qualifier: `String` |
| `SYSTEM_TRANSLATE_PID_TO_PROCESS` | `u32` | Read | No | qualifier: `i32` |
| `SYSTEM_PROCESS_INPUT_MUTE` | `bool` | Read/Write | Yes | — |
| `SYSTEM_PROCESS_IS_MAIN` | `bool` | Read | No | — |
| `SYSTEM_RUN_LOOP` | `Option<RunLoop>` | Read/Write | No | deprecated |
| `SYSTEM_DEVICE_FOR_UID` | `ValueTranslation<String, u32>` | Read | No | translate, deprecated |
| `SYSTEM_PLUGIN_FOR_BUNDLE_ID` | `ValueTranslation<String, u32>` | Read | No | translate, deprecated |
| `SYSTEM_BOOT_CHIME_VOLUME_SCALAR` | `f32` | Read/Write | Yes | deprecated |
| `SYSTEM_BOOT_CHIME_VOLUME_DECIBELS` | `f32` | Read/Write | Yes | deprecated |
| `SYSTEM_BOOT_CHIME_VOLUME_RANGE_DECIBELS` | `DBRange` | Read | No | deprecated |
| `SYSTEM_BOOT_CHIME_VOLUME_SCALAR_TO_DECIBELS` | `f32` | Read | No | translate, deprecated |
| `SYSTEM_BOOT_CHIME_VOLUME_DECIBELS_TO_SCALAR` | `f32` | Read | No | translate, deprecated |
| `SYSTEM_BOOT_CHIME_VOLUME_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | deprecated |

### Process properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `PROCESS_PID` | `i32` | Read | No | — |
| `PROCESS_BUNDLE_ID` | `String` | Read | No | — |
| `PROCESS_IS_RUNNING` | `bool` | Read | Yes | — |
| `PROCESS_IS_RUNNING_INPUT` | `bool` | Read | Yes | — |
| `PROCESS_IS_RUNNING_OUTPUT` | `bool` | Read | Yes | — |
| `PROCESS_INPUT_DEVICES` | `Vec<u32>` | Read | Yes | — |
| `PROCESS_OUTPUT_DEVICES` | `Vec<u32>` | Read | Yes | — |

### Tap properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `TAP_UID` | `String` | Read | No | — |
| `TAP_FORMAT` | `StreamDescription` | Read | Yes | — |
| `TAP_DESCRIPTION` | `TapDescription` | Read/Write | Yes | `process-tap` feature |

### Sub-device properties

For the sub-devices an aggregate device owns, which are in its `OBJECT_OWNED_OBJECTS` with the class `asub`.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `SUB_DEVICE_EXTRA_LATENCY` | `f64` | Read/Write | Yes | — |
| `SUB_DEVICE_DRIFT_COMPENSATION` | `bool` | Read/Write | Yes | — |
| `SUB_DEVICE_DRIFT_COMPENSATION_QUALITY` | `u32` | Read/Write | Yes | — |

### Sub-tap properties

For the IDs in `AGGREGATE_SUB_TAP_LIST`.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `SUB_TAP_EXTRA_LATENCY` | `f64` | Read/Write | Yes | — |
| `SUB_TAP_DRIFT_COMPENSATION` | `bool` | Read/Write | Yes | — |
| `SUB_TAP_DRIFT_COMPENSATION_QUALITY` | `u32` | Read/Write | Yes | — |

### Box properties

For the IDs in `SYSTEM_BOX_LIST`.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `BOX_UID` | `String` | Read | No | — |
| `BOX_TRANSPORT_TYPE` | `TransportType` | Read | No | — |
| `BOX_HAS_AUDIO` | `bool` | Read | No | — |
| `BOX_HAS_VIDEO` | `bool` | Read | No | — |
| `BOX_HAS_MIDI` | `bool` | Read | No | — |
| `BOX_IS_PROTECTED` | `bool` | Read | No | — |
| `BOX_ACQUIRED` | `bool` | Read/Write | Yes | — |
| `BOX_ACQUISITION_FAILED` | `i32` | Read | Yes | — |
| `BOX_DEVICE_LIST` | `Vec<u32>` | Read | Yes | — |
| `BOX_CLOCK_DEVICE_LIST` | `Vec<u32>` | Read | Yes | — |

### Clock device properties

For the IDs in `SYSTEM_CLOCK_DEVICE_LIST`.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `CLOCK_UID` | `String` | Read | No | — |
| `CLOCK_TRANSPORT_TYPE` | `TransportType` | Read | No | — |
| `CLOCK_DOMAIN` | `u32` | Read | Yes | — |
| `CLOCK_IS_ALIVE` | `bool` | Read | Yes | — |
| `CLOCK_IS_RUNNING` | `bool` | Read | Yes | — |
| `CLOCK_LATENCY` | `u32` | Read | Yes | — |
| `CLOCK_CONTROL_LIST` | `Vec<u32>` | Read | Yes | — |
| `CLOCK_NOMINAL_SAMPLE_RATE` | `f64` | Read/Write | Yes | — |
| `CLOCK_AVAILABLE_SAMPLE_RATES` | `Vec<SampleRateRange>` | Read | Yes | — |

### Plug-in properties

For the IDs in `SYSTEM_PLUGIN_LIST`. Reading `PLUGIN_CREATE_AGGREGATE_DEVICE` creates the device.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `PLUGIN_BUNDLE_ID` | `String` | Read | No | — |
| `PLUGIN_DEVICE_LIST` | `Vec<u32>` | Read | Yes | — |
| `PLUGIN_TRANSLATE_UID_TO_DEVICE` | `u32` | Read | No | qualifier: `String` |
| `PLUGIN_BOX_LIST` | `Vec<u32>` | Read | Yes | — |
| `PLUGIN_TRANSLATE_UID_TO_BOX` | `u32` | Read | No | qualifier: `String` |
| `PLUGIN_CLOCK_DEVICE_LIST` | `Vec<u32>` | Read | Yes | — |
| `PLUGIN_TRANSLATE_UID_TO_CLOCK_DEVICE` | `u32` | Read | No | qualifier: `String` |
| `PLUGIN_RESOURCE_BUNDLE` | `String` | Read | No | — |
| `PLUGIN_CREATE_AGGREGATE_DEVICE` | `u32` | Read | No | qualifier: `PropertyList` |
| `PLUGIN_DESTROY_AGGREGATE_DEVICE` | `u32` | Read | No | translate |

### Transport manager properties

For the IDs in `SYSTEM_TRANSPORT_MANAGER_LIST`. Reading `TRANSPORT_MANAGER_CREATE_END_POINT_DEVICE` creates the device.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `TRANSPORT_MANAGER_END_POINT_LIST` | `Vec<u32>` | Read | Yes | — |
| `TRANSPORT_MANAGER_TRANSLATE_UID_TO_END_POINT` | `u32` | Read | No | qualifier: `String` |
| `TRANSPORT_MANAGER_TRANSPORT_TYPE` | `TransportType` | Read | No | — |
| `TRANSPORT_MANAGER_CREATE_END_POINT_DEVICE` | `u32` | Read | No | qualifier: `PropertyList` |
| `TRANSPORT_MANAGER_DESTROY_END_POINT_DEVICE` | `u32` | Read | No | translate |

### Control properties

For the IDs in `DEVICE_CONTROL_LIST` and `CLOCK_CONTROL_LIST`. Each control only has the properties of its own kind, plus the `CONTROL_*` ones.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `CONTROL_SCOPE` | `Scope` | Read | No | — |
| `CONTROL_ELEMENT` | `u32` | Read | No | — |
| `CONTROL_VARIANT` | `u32` | Read | No | deprecated |
| `SLIDER_CONTROL_VALUE` | `u32` | Read/Write | Yes | — |
| `SLIDER_CONTROL_RANGE` | `SliderRange` | Read | No | — |
| `LEVEL_CONTROL_SCALAR` | `f32` | Read/Write | Yes | — |
| `LEVEL_CONTROL_DECIBELS` | `f32` | Read/Write | Yes | — |
| `LEVEL_CONTROL_RANGE_DECIBELS` | `DBRange` | Read | No | — |
| `LEVEL_CONTROL_SCALAR_TO_DECIBELS` | `f32` | Read | No | translate |
| `LEVEL_CONTROL_DECIBELS_TO_SCALAR` | `f32` | Read | No | translate |
| `LEVEL_CONTROL_TRANSFER_FUNCTION` | `VolumeTransferFunction` | Read/Write | Yes | deprecated |
| `BOOLEAN_CONTROL_VALUE` | `bool` | Read/Write | Yes | — |
| `SELECTOR_CONTROL_CURRENT_ITEM` | `Vec<u32>` | Read/Write | Yes | — |
| `SELECTOR_CONTROL_AVAILABLE_ITEMS` | `Vec<u32>` | Read | Yes | — |
| `SELECTOR_CONTROL_ITEM_NAME` | `String` | Read | No | qualifier: `u32` |
| `SELECTOR_CONTROL_ITEM_KIND` | `u32` | Read | No | qualifier: `u32` |
| `STEREO_PAN_CONTROL_VALUE` | `f32` | Read/Write | Yes | — |
| `STEREO_PAN_CONTROL_CHANNELS` | `ChannelPair` | Read | No | — |

### Audio Unit properties

These, and every table after them, need the `audio-units` feature.

Most units have some of these. `UNIT_INPUT_*` and `UNIT_OUTPUT_*` take the bus as their element.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `UNIT_CLASS_INFO` | `PropertyList` | Read/Write | Yes | — |
| `UNIT_PART_CLASS_INFO` | `PropertyList` | Read/Write | Yes | element |
| `UNIT_INPUT_MAKE_CONNECTION` | `UnitConnection` | Write | No | element |
| `UNIT_INPUT_SAMPLE_RATE` | `f64` | Read/Write | Yes | element |
| `UNIT_OUTPUT_SAMPLE_RATE` | `f64` | Read/Write | Yes | element |
| `UNIT_PARAMETER_LIST` | `Vec<u32>` | Read | Yes | — |
| `UNIT_INPUT_PARAMETER_LIST` | `Vec<u32>` | Read | Yes | element |
| `UNIT_OUTPUT_PARAMETER_LIST` | `Vec<u32>` | Read | Yes | element |
| `UNIT_PARAMETER_INFO` | `UnitParameterInfo` | Read | Yes | element |
| `UNIT_INPUT_PARAMETER_INFO` | `UnitParameterInfo` | Read | Yes | element |
| `UNIT_OUTPUT_PARAMETER_INFO` | `UnitParameterInfo` | Read | Yes | element |
| `UNIT_FAST_DISPATCH` | `UnitFunctionPointer` | Read | No | element |
| `UNIT_CPU_LOAD` | `f64` | Read | No | — |
| `UNIT_INPUT_STREAM_FORMAT` | `StreamDescription` | Read/Write | Yes | element |
| `UNIT_OUTPUT_STREAM_FORMAT` | `StreamDescription` | Read/Write | Yes | element |
| `UNIT_ELEMENT_COUNT` | `u32` | Read/Write | Yes | — |
| `UNIT_INPUT_ELEMENT_COUNT` | `u32` | Read/Write | Yes | — |
| `UNIT_OUTPUT_ELEMENT_COUNT` | `u32` | Read/Write | Yes | — |
| `UNIT_LATENCY` | `f64` | Read | Yes | — |
| `UNIT_SUPPORTED_NUM_CHANNELS` | `Vec<ChannelSupport>` | Read | Yes | — |
| `UNIT_MAXIMUM_FRAMES_PER_SLICE` | `u32` | Read/Write | Yes | — |
| `UNIT_SET_EXTERNAL_BUFFER` | `UnitExternalBuffer` | Write | No | — |
| `UNIT_PARAMETER_VALUE_STRINGS` | `Vec<String>` | Read | Yes | element |
| `UNIT_INPUT_PARAMETER_VALUE_STRINGS` | `Vec<String>` | Read | Yes | element |
| `UNIT_OUTPUT_PARAMETER_VALUE_STRINGS` | `Vec<String>` | Read | Yes | element |
| `UNIT_UI_COMPONENT_LIST` | `Vec<ComponentDescription>` | Read | No | — |
| `UNIT_INPUT_UI_COMPONENT_LIST` | `Vec<ComponentDescription>` | Read | No | element |
| `UNIT_OUTPUT_UI_COMPONENT_LIST` | `Vec<ComponentDescription>` | Read | No | element |
| `UNIT_INPUT_AUDIO_CHANNEL_LAYOUT` | `ChannelLayout` | Read/Write | Yes | element |
| `UNIT_OUTPUT_AUDIO_CHANNEL_LAYOUT` | `ChannelLayout` | Read/Write | Yes | element |
| `UNIT_TAIL_TIME` | `f64` | Read | Yes | — |
| `UNIT_BYPASS_EFFECT` | `bool` | Read/Write | Yes | — |
| `UNIT_LAST_RENDER_ERROR` | `i32` | Read | Yes | — |
| `UNIT_INPUT_SET_RENDER_CALLBACK` | `UnitRenderCallback` | Write | No | element |
| `UNIT_FACTORY_PRESETS` | `Vec<UnitPreset>` | Read | Yes | — |
| `UNIT_CONTEXT_NAME` | `String` | Read/Write | Yes | — |
| `UNIT_RENDER_QUALITY` | `u32` | Read/Write | Yes | — |
| `UNIT_HOST_CALLBACKS` | `UnitHostCallbacks` | Write | No | — |
| `UNIT_IN_PLACE_PROCESSING` | `bool` | Read/Write | Yes | — |
| `UNIT_ELEMENT_NAME` | `String` | Read/Write | Yes | — |
| `UNIT_INPUT_ELEMENT_NAME` | `String` | Read/Write | Yes | element |
| `UNIT_OUTPUT_ELEMENT_NAME` | `String` | Read/Write | Yes | element |
| `UNIT_COCOA_UI` | `CocoaViewInfo` | Read | Yes | — |
| `UNIT_INPUT_SUPPORTED_CHANNEL_LAYOUT_TAGS` | `Vec<ChannelLayoutTag>` | Read | Yes | element |
| `UNIT_OUTPUT_SUPPORTED_CHANNEL_LAYOUT_TAGS` | `Vec<ChannelLayoutTag>` | Read | Yes | element |
| `UNIT_PARAMETER_ID_NAME` | `UnitParameterName` | Read | No | translate |
| `UNIT_INPUT_PARAMETER_ID_NAME` | `UnitParameterName` | Read | No | element, translate |
| `UNIT_OUTPUT_PARAMETER_ID_NAME` | `UnitParameterName` | Read | No | element, translate |
| `UNIT_PARAMETER_CLUMP_NAME` | `UnitParameterName` | Read | No | translate |
| `UNIT_INPUT_PARAMETER_CLUMP_NAME` | `UnitParameterName` | Read | No | element, translate |
| `UNIT_OUTPUT_PARAMETER_CLUMP_NAME` | `UnitParameterName` | Read | No | element, translate |
| `UNIT_PRESENT_PRESET` | `UnitPreset` | Read/Write | Yes | — |
| `UNIT_PART_PRESENT_PRESET` | `UnitPreset` | Read/Write | Yes | element |
| `UNIT_OFFLINE_RENDER` | `bool` | Read/Write | Yes | — |
| `UNIT_PARAMETER_STRING_FROM_VALUE` | `UnitParameterString` | Read | No | translate |
| `UNIT_INPUT_PARAMETER_STRING_FROM_VALUE` | `UnitParameterString` | Read | No | element, translate |
| `UNIT_OUTPUT_PARAMETER_STRING_FROM_VALUE` | `UnitParameterString` | Read | No | element, translate |
| `UNIT_PARAMETER_VALUE_FROM_STRING` | `UnitParameterValue` | Read | No | translate |
| `UNIT_INPUT_PARAMETER_VALUE_FROM_STRING` | `UnitParameterValue` | Read | No | element, translate |
| `UNIT_OUTPUT_PARAMETER_VALUE_FROM_STRING` | `UnitParameterValue` | Read | No | element, translate |
| `UNIT_ICON_LOCATION` | `PathBuf` | Read | No | — |
| `UNIT_INPUT_PRESENTATION_LATENCY` | `f64` | Write | No | element |
| `UNIT_OUTPUT_PRESENTATION_LATENCY` | `f64` | Write | No | element |
| `UNIT_DEPENDENT_PARAMETERS` | `Vec<DependentParameter>` | Read | Yes | — |
| `UNIT_INPUT_DEPENDENT_PARAMETERS` | `Vec<DependentParameter>` | Read | Yes | element |
| `UNIT_OUTPUT_DEPENDENT_PARAMETERS` | `Vec<DependentParameter>` | Read | Yes | element |
| `UNIT_HOST_IDENTIFIER` | `UnitHostIdentifier` | Write | No | — |
| `UNIT_MIDI_OUTPUT_CALLBACK_INFO` | `Vec<String>` | Read | Yes | — |
| `UNIT_MIDI_OUTPUT_CALLBACK` | `MIDIOutputCallback` | Write | No | — |
| `UNIT_INPUT_SAMPLES_IN_OUTPUT` | `InputSamplesInOutputCallback` | Write | No | — |
| `UNIT_CLASS_INFO_FROM_DOCUMENT` | `PropertyList` | Read/Write | Yes | — |
| `UNIT_INPUT_SHOULD_ALLOCATE_BUFFER` | `bool` | Read/Write | Yes | element |
| `UNIT_OUTPUT_SHOULD_ALLOCATE_BUFFER` | `bool` | Read/Write | Yes | element |
| `UNIT_FREQUENCY_RESPONSE` | `Vec<FrequencyResponseBin>` | Read | Yes | translate |
| `UNIT_INPUT_FREQUENCY_RESPONSE` | `Vec<FrequencyResponseBin>` | Read | Yes | element, translate |
| `UNIT_OUTPUT_FREQUENCY_RESPONSE` | `Vec<FrequencyResponseBin>` | Read | Yes | element, translate |
| `UNIT_PARAMETER_HISTORY_INFO` | `UnitParameterHistory` | Read | No | — |
| `UNIT_NICK_NAME` | `String` | Read/Write | Yes | — |
| `UNIT_REQUEST_VIEW_CONTROLLER` | `ViewControllerRequest` | Write | No | — |
| `UNIT_PARAMETERS_FOR_OVERVIEW` | `Vec<UnitParameter>` | Read | No | — |
| `UNIT_SUPPORTS_MPE` | `bool` | Read | No | — |
| `UNIT_RENDER_CONTEXT_OBSERVER` | `RenderContextObserver` | Read | No | — |
| `UNIT_LAST_RENDER_SAMPLE_TIME` | `f64` | Read | No | — |
| `UNIT_LOADED_OUT_OF_PROCESS` | `bool` | Read | No | — |
| `UNIT_MIDI_OUTPUT_EVENT_LIST_CALLBACK` | `MIDIEventListCallback` | Write | No | — |
| `UNIT_MIDI_PROTOCOL` | `MIDIProtocol` | Read | Yes | — |
| `UNIT_HOST_MIDI_PROTOCOL` | `MIDIProtocol` | Write | No | — |
| `UNIT_MIDI_OUTPUT_BUFFER_SIZE_HINT` | `u32` | Read/Write | Yes | — |
| `UNIT_REMOTE_CONTROL_EVENT_LISTENER` | `RemoteControlEventListener` | Write | No | — |
| `UNIT_IS_INTER_APP_CONNECTED` | `bool` | Read | Yes | — |
| `UNIT_PEER_URL` | `String` | Read | No | — |

### Audio Unit MIDI properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `UNIT_ALL_PARAMETER_MIDI_MAPPINGS` | `Vec<ParameterMIDIMapping>` | Read/Write | Yes | — |
| `UNIT_INPUT_ALL_PARAMETER_MIDI_MAPPINGS` | `Vec<ParameterMIDIMapping>` | Read/Write | Yes | element |
| `UNIT_OUTPUT_ALL_PARAMETER_MIDI_MAPPINGS` | `Vec<ParameterMIDIMapping>` | Read/Write | Yes | element |
| `UNIT_ADD_PARAMETER_MIDI_MAPPING` | `Vec<ParameterMIDIMapping>` | Write | No | — |
| `UNIT_INPUT_ADD_PARAMETER_MIDI_MAPPING` | `Vec<ParameterMIDIMapping>` | Write | No | element |
| `UNIT_OUTPUT_ADD_PARAMETER_MIDI_MAPPING` | `Vec<ParameterMIDIMapping>` | Write | No | element |
| `UNIT_REMOVE_PARAMETER_MIDI_MAPPING` | `Vec<ParameterMIDIMapping>` | Write | No | — |
| `UNIT_INPUT_REMOVE_PARAMETER_MIDI_MAPPING` | `Vec<ParameterMIDIMapping>` | Write | No | element |
| `UNIT_OUTPUT_REMOVE_PARAMETER_MIDI_MAPPING` | `Vec<ParameterMIDIMapping>` | Write | No | element |
| `UNIT_HOT_MAP_PARAMETER_MIDI_MAPPING` | `ParameterMIDIMapping` | Read/Write | Yes | — |
| `UNIT_INPUT_HOT_MAP_PARAMETER_MIDI_MAPPING` | `ParameterMIDIMapping` | Read/Write | Yes | element |
| `UNIT_OUTPUT_HOT_MAP_PARAMETER_MIDI_MAPPING` | `ParameterMIDIMapping` | Read/Write | Yes | element |

### Music device properties

For instruments, including `AUSampler` and `AUMIDISynth`.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `MUSIC_DEVICE_MIDI_XML_NAMES` | `PathBuf` | Read | Yes | — |
| `MUSIC_DEVICE_PART_GROUP` | `u32` | Read/Write | Yes | element |
| `MUSIC_DEVICE_DUAL_SCHEDULING_MODE` | `bool` | Write | No | — |
| `MUSIC_DEVICE_SUPPORTS_START_STOP_NOTE` | `bool` | Read | No | — |
| `MUSIC_DEVICE_INSTRUMENT_COUNT` | `u32` | Read | Yes | — |
| `MUSIC_DEVICE_INSTRUMENT_NUMBER` | `u32` | Read | No | element |
| `MUSIC_DEVICE_INSTRUMENT_NAME` | `String` | Read | No | element |
| `MUSIC_DEVICE_BANK_NAME` | `String` | Read | Yes | — |
| `MUSIC_DEVICE_SOUND_BANK_URL` | `PathBuf` | Read/Write | Yes | — |
| `MUSIC_DEVICE_SOUND_BANK_DATA` | `Vec<u8>` | Read/Write | No | — |
| `MUSIC_DEVICE_STREAM_FROM_DISK` | `bool` | Read/Write | Yes | — |
| `MUSIC_DEVICE_SOUND_BANK_FS_REF` | `Vec<u8>` | Read/Write | Yes | — |
| `MUSIC_DEVICE_GROUP_OUTPUT_BUS` | `u32` | Read/Write | Yes | element, deprecated |
| `MUSIC_DEVICE_SOUND_BANK_FS_SPEC` | `Vec<u8>` | Read/Write | Yes | deprecated |
| `MIDI_SYNTH_ENABLE_PRELOAD` | `bool` | Write | No | — |
| `SAMPLER_LOAD_INSTRUMENT` | `SamplerInstrument` | Write | No | — |
| `SAMPLER_LOAD_AUDIO_FILES` | `Vec<PathBuf>` | Write | No | — |
| `SAMPLER_LOAD_PRESET_FROM_BANK` | `SamplerBankPreset` | Write | No | deprecated |

### Offline, panner and migration properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `OFFLINE_UNIT_INPUT_SIZE` | `u64` | Read/Write | Yes | — |
| `OFFLINE_UNIT_OUTPUT_SIZE` | `u64` | Read | Yes | — |
| `OFFLINE_UNIT_START_OFFSET` | `u64` | Read/Write | Yes | — |
| `OFFLINE_UNIT_PREFLIGHT_REQUIREMENTS` | `OfflinePreflight` | Read | Yes | — |
| `OFFLINE_UNIT_PREFLIGHT_NAME` | `String` | Read | Yes | — |
| `PANNER_DISTANCE_ATTENUATION_DATA` | `Vec<DistanceAttenuation>` | Read | No | deprecated |
| `MIGRATE_FROM_PLUGIN` | `Vec<OtherPluginDescription>` | Read | No | — |
| `MIGRATE_OLD_AUTOMATION` | `ParameterValueTranslation` | Read | No | translate |

### Output and converter unit properties

`OUTPUT_UNIT_*` are for units that play to or record from a device.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `CONVERTER_SAMPLE_RATE_CONVERTER_COMPLEXITY` | `SampleRateConverterComplexity` | Read/Write | Yes | — |
| `OUTPUT_UNIT_CURRENT_DEVICE` | `u32` | Read/Write | Yes | — |
| `OUTPUT_UNIT_IS_RUNNING` | `bool` | Read | Yes | — |
| `OUTPUT_UNIT_INPUT_CHANNEL_MAP` | `Vec<i32>` | Read/Write | Yes | element |
| `OUTPUT_UNIT_OUTPUT_CHANNEL_MAP` | `Vec<i32>` | Read/Write | Yes | element |
| `OUTPUT_UNIT_INPUT_ENABLE_IO` | `bool` | Read/Write | Yes | — |
| `OUTPUT_UNIT_OUTPUT_ENABLE_IO` | `bool` | Read/Write | Yes | — |
| `OUTPUT_UNIT_INPUT_HAS_IO` | `bool` | Read | Yes | — |
| `OUTPUT_UNIT_OUTPUT_HAS_IO` | `bool` | Read | Yes | — |
| `OUTPUT_UNIT_START_TIME` | `UnitStartTime` | Write | No | — |
| `OUTPUT_UNIT_SET_INPUT_CALLBACK` | `UnitRenderCallback` | Write | No | — |
| `OUTPUT_UNIT_START_TIMESTAMPS_AT_ZERO` | `bool` | Read/Write | Yes | — |
| `OUTPUT_UNIT_OS_WORKGROUP` | `OSWorkgroup` | Read | Yes | — |
| `OUTPUT_UNIT_MIDI_CALLBACKS` | `MIDICallbacks` | Write | No | — |
| `OUTPUT_UNIT_HOST_RECEIVES_REMOTE_CONTROL_EVENTS` | `bool` | Read | Yes | — |
| `OUTPUT_UNIT_REMOTE_CONTROL_TO_HOST` | `RemoteControlEvent` | Write | No | — |
| `OUTPUT_UNIT_HOST_TRANSPORT_STATE` | `u32` | Read | Yes | — |
| `OUTPUT_UNIT_NODE_COMPONENT_DESCRIPTION` | `ComponentDescription` | Read | No | — |

### Voice processing unit properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `VOICE_UNIT_BYPASS` | `bool` | Read/Write | Yes | — |
| `VOICE_UNIT_ENABLE_AGC` | `bool` | Read/Write | Yes | — |
| `VOICE_UNIT_MUTE_OUTPUT` | `bool` | Read/Write | Yes | — |
| `VOICE_UNIT_MUTED_SPEECH_ACTIVITY_LISTENER` | `MutedSpeechActivityListener` | Write | No | — |
| `VOICE_UNIT_OTHER_AUDIO_DUCKING` | `DuckingConfiguration` | Read/Write | Yes | — |
| `VOICE_UNIT_QUALITY` | `u32` | Read/Write | Yes | deprecated |

### EQ and mixer unit properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `EQ_UNIT_NUMBER_OF_BANDS` | `u32` | Read/Write | Yes | — |
| `EQ_UNIT_MAX_NUMBER_OF_BANDS` | `u32` | Read | No | — |
| `EQ_UNIT_BIQUAD_COEFFICIENTS` | `Vec<f64>` | Read | No | — |
| `MIXER_UNIT_METERING_MODE` | `bool` | Read/Write | Yes | — |
| `MIXER_UNIT_INPUT_METERING_MODE` | `bool` | Read/Write | Yes | element |
| `MIXER_UNIT_OUTPUT_METERING_MODE` | `bool` | Read/Write | Yes | element |
| `MIXER_UNIT_MATRIX_LEVELS` | `Vec<f32>` | Read/Write | No | — |
| `MIXER_UNIT_INPUT_MATRIX_LEVELS` | `Vec<f32>` | Read/Write | No | element |
| `MIXER_UNIT_MATRIX_DIMENSIONS` | `MatrixDimensions` | Read | Yes | — |
| `MIXER_UNIT_METER_CLIPPING` | `MeterClipping` | Read | No | — |
| `MIXER_UNIT_INPUT_ANCHOR_TIME_STAMP` | `Time` | Read/Write | No | element |

### Spatial mixer and audio mix unit properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `SPATIAL_MIXER_REVERB_ROOM_TYPE` | `ReverbRoomType` | Read/Write | Yes | — |
| `SPATIAL_MIXER_USES_INTERNAL_REVERB` | `bool` | Read/Write | Yes | — |
| `SPATIAL_MIXER_INPUT_SPATIALIZATION_ALGORITHM` | `SpatializationAlgorithm` | Read/Write | Yes | element |
| `SPATIAL_MIXER_INPUT_RENDERING_FLAGS` | `SpatialMixerRenderingFlags` | Read/Write | Yes | element |
| `SPATIAL_MIXER_INPUT_SOURCE_MODE` | `SpatialMixerSourceMode` | Read/Write | Yes | element |
| `SPATIAL_MIXER_INPUT_DISTANCE_PARAMS` | `MixerDistanceParams` | Read/Write | Yes | element |
| `SPATIAL_MIXER_INPUT_ATTENUATION_CURVE` | `AttenuationCurve` | Read/Write | Yes | element |
| `SPATIAL_MIXER_OUTPUT_TYPE` | `SpatialMixerOutputType` | Read/Write | Yes | — |
| `SPATIAL_MIXER_INPUT_POINT_SOURCE_IN_HEAD_MODE` | `PointSourceInHeadMode` | Read/Write | Yes | element |
| `SPATIAL_MIXER_ENABLE_HEAD_TRACKING` | `bool` | Read/Write | Yes | — |
| `SPATIAL_MIXER_PERSONALIZED_HRTF_MODE` | `PersonalizedHRTFMode` | Read/Write | Yes | — |
| `SPATIAL_MIXER_IS_USING_PERSONALIZED_HRTF` | `bool` | Read | Yes | — |
| `AUDIO_MIX_SPATIAL_METADATA` | `Option<Vec<u8>>` | Read/Write | Yes | — |
| `AUDIO_MIX_ENABLE_SPATIALIZATION` | `bool` | Read/Write | Yes | — |
| `MIXER_3D_INPUT_DOPPLER_SHIFT` | `bool` | Write | Yes | element, deprecated |
| `MIXER_3D_INPUT_DISTANCE_ATTENUATION` | `Vec<u8>` | Read/Write | Yes | element, deprecated |
| `MIXER_3D_REVERB_PRESET` | `Vec<u8>` | Read/Write | Yes | deprecated |
| `MIXER_3D_PANNER_MODE` | `u32` | Read/Write | Yes | deprecated |
| `MIXER_3D_OUTPUT_SPEAKER_CONFIGURATION` | `SpeakerConfiguration` | Read/Write | Yes | element, deprecated |

### Player and deferred renderer unit properties

`FILE_PLAYER_*` work on the file player, which also has the `SCHEDULED_PLAYER_*` ones.

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `SCHEDULED_PLAYER_SCHEDULE_SLICE` | `ScheduledAudioSlice` | Write | No | — |
| `SCHEDULED_PLAYER_START_TIME_STAMP` | `Time` | Read/Write | Yes | — |
| `SCHEDULED_PLAYER_CURRENT_PLAY_TIME` | `Time` | Read | No | — |
| `FILE_PLAYER_FILE_IDS` | `Vec<AudioFile>` | Write | No | — |
| `FILE_PLAYER_FILE_REGION` | `ScheduledFileRegion` | Write | No | — |
| `FILE_PLAYER_PRIME` | `u32` | Write | No | — |
| `FILE_PLAYER_BUFFER_SIZE_FRAMES` | `u32` | Read/Write | No | — |
| `FILE_PLAYER_NUMBER_BUFFERS` | `u32` | Read/Write | No | — |
| `DEFERRED_RENDERER_PULL_SIZE` | `u32` | Read/Write | Yes | — |
| `DEFERRED_RENDERER_EXTRA_LATENCY` | `u32` | Read/Write | Yes | — |
| `DEFERRED_RENDERER_WAIT_FRAMES` | `u32` | Read/Write | Yes | — |

### Network unit properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `NET_RECEIVE_HOSTNAME` | `String` | Read/Write | Yes | — |
| `NET_RECEIVE_PASSWORD` | `String` | Read/Write | Yes | — |
| `NET_SEND_PORT_NUMBER` | `u32` | Read/Write | Yes | — |
| `NET_SEND_TRANSMISSION_FORMAT` | `StreamDescription` | Read/Write | Yes | — |
| `NET_SEND_TRANSMISSION_FORMAT_INDEX` | `NetSendFormat` | Read/Write | Yes | — |
| `NET_SEND_SERVICE_NAME` | `String` | Read/Write | Yes | — |
| `NET_SEND_DISCONNECT` | `bool` | Read/Write | Yes | — |
| `NET_SEND_PASSWORD` | `String` | Read/Write | Yes | — |

### Deprecated Audio Unit properties

| Constant | Type | Access | Listenable | Extra |
|---|---|---|---|---|
| `UNIT_SRC_ALGORITHM` | `u32` | Read/Write | Yes | deprecated |
| `UNIT_MIDI_CONTROL_MAPPING` | `Vec<MIDIControlMapping>` | Read | Yes | deprecated |
| `UNIT_CURRENT_PRESET` | `UnitPreset` | Read/Write | Yes | deprecated |

## Error handling

All fallible operations return `Result<T, CoreAudioError>`. The error type wraps a typed `ErrorKind` enum and the raw `OSStatus` code. You can match on the kind or inspect the four-character code string:

```rust
use coreaudio::ErrorKind;

match device.get_property(DEVICE_NAME) {
    Ok(name) => println!("{name}"),
    Err(e) => match e.kind() {
        ErrorKind::BadDevice => println!("Invalid device"),
        ErrorKind::Permissions => println!("Device is hogged by another process"),
        _ => println!("Error: {} ('{}')", e, e.stringify_code()),
    }
}
```

## Supported audio formats

The `FormatId` enum covers Linear PCM, AAC (Standard, HE, HEv2, LD, ELD, ELDv2, ELD+SBR, Spatial), Apple Lossless, AC-3, Enhanced AC-3, APAC, AES3, A-Law, AMR, AMR-WB, Opus, and MP3. Unrecognised format IDs are preserved as `FormatId::Unknown(u32)`.

## Roadmap

- Optional `usbmuxd` feature for enabling and disabling connected devices that communicate over usbmuxd
- Add new wrappers and 'multi-properties' that combine multiple properties into one for things that shouldn't have to be seperate calls

## Disclaimer
Apple's documentation on what properties can be listened to is pretty much non existant.
Because of this, almost all writable properties have been made listenable and it will return an error if it turns out not to be.

If you know of any documentation or if a specific property is incorrectly set, please make an issue in the repository and I will fix it at my earliest convenience.

## License

See LICENSE file for details.
