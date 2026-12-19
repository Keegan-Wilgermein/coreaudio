//! # Unit
//!
//! Audio Units that come with macOS, rendered offline so nothing is played

use coreaudio::{
    AUDIO_MIX_SPATIAL_METADATA, AudioComponent, AudioFile, AudioUnit, ComponentDescription,
    ErrorKind, FILE_PLAYER_FILE_IDS, FILE_PLAYER_FILE_REGION, FILE_PLAYER_PRIME,
    FrequencyResponseBin, MissingElement, SCHEDULED_PLAYER_SCHEDULE_SLICE,
    SCHEDULED_PLAYER_START_TIME_STAMP, ScheduledAudioSlice, ScheduledFileRegion, Time,
    UNIT_CLASS_INFO, UNIT_FACTORY_PRESETS, UNIT_FREQUENCY_RESPONSE, UNIT_INPUT_MAKE_CONNECTION,
    UNIT_INPUT_SET_RENDER_CALLBACK, UNIT_MAXIMUM_FRAMES_PER_SLICE, UNIT_PARAMETER_INFO,
    UNIT_PARAMETER_LIST, UNIT_PARAMETER_STRING_FROM_VALUE, UNIT_PARAMETER_VALUE_FROM_STRING,
    UNIT_PRESENT_PRESET, UnitConnection, UnitParameterString, UnitPreset, UnitRenderCallback,
    UnitScope,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

/// Frames in each render
const FRAMES: usize = 256;

/// Runs every Audio Unit test
pub fn run() {
    components();
    parameters();
    parameter_strings();
    presets();
    frequency_response();
    render_callback();
    connection();
    disconnection();
    spatial_metadata();
    scheduled_slice();
    file_player();
    listeners();
}

/// Makes one of Apple's Audio Units
fn apple(kind: &[u8; 4], sub_kind: &[u8; 4]) -> AudioUnit {
    AudioUnit::new(ComponentDescription::new(*kind, *sub_kind, *b"appl")).unwrap()
}

/// A mixer with its volumes turned up, which makes `sample` on every channel
fn constant_mixer(sample: f32) -> AudioUnit {
    let mixer = apple(b"aumx", b"mcmx");
    mixer
        .set_property(
            UNIT_INPUT_SET_RENDER_CALLBACK.for_element(0),
            UnitRenderCallback::new(move |render| {
                for buffer in 0..render.buffer_count() {
                    render.samples(buffer).fill(sample);
                }
            }),
        )
        .unwrap();
    full_volume(&mixer);
    mixer
}

/// The multichannel mixer starts silent
fn full_volume(mixer: &AudioUnit) {
    for scope in [UnitScope::Input, UnitScope::Output] {
        mixer.set_parameter(0, scope, 0, 1.0).unwrap();
    }
}

/// Renders block number `block` in stereo
fn render(unit: &mut AudioUnit, block: usize) -> Vec<Vec<f32>> {
    let mut output = vec![Vec::new(); 2];
    let time = Time::from_sample_time((block * FRAMES) as f64);
    unit.render(0, time, FRAMES as u32, &mut output).unwrap();
    assert!(output.iter().all(|channel| channel.len() == FRAMES));
    output
}

fn components() {
    let wanted = ComponentDescription::new(*b"aufx", *b"dely", *b"appl");
    let found = AudioComponent::find(wanted);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name().unwrap(), "Apple: AUDelay");
    assert_eq!(found[0].description().unwrap().sub_kind, wanted.sub_kind);
    found[0].new_unit().unwrap();

    // An empty description matches everything
    assert!(AudioComponent::find(ComponentDescription::default()).len() > 1);
    assert!(AudioUnit::new(ComponentDescription::new(*b"none", *b"none", *b"none")).is_err());
}

/// Every parameter starts at the default its information gives
fn parameters() {
    let delay = apple(b"aufx", b"dely");
    let parameters = delay.get_property(UNIT_PARAMETER_LIST).unwrap();
    assert!(!parameters.is_empty());

    for id in parameters {
        let info = delay
            .get_property(UNIT_PARAMETER_INFO.for_element(id))
            .unwrap();
        assert!(!info.name.is_empty());
        assert!((info.min..=info.max).contains(&info.default));
        assert_eq!(
            delay.get_parameter(id, UnitScope::Global, 0).unwrap(),
            info.default
        );

        delay
            .set_parameter(id, UnitScope::Global, 0, info.max)
            .unwrap();
        assert_eq!(
            delay.get_parameter(id, UnitScope::Global, 0).unwrap(),
            info.max
        );
    }
}

/// The merger's volumes are one of the few that Apple gives as text
fn parameter_strings() {
    let merger = apple(b"aufc", b"merg");

    let string = merger
        .translate(
            UNIT_PARAMETER_STRING_FROM_VALUE,
            UnitParameterString::new(0, Some(0.0)),
        )
        .unwrap();
    assert!(string.text.is_some_and(|text| !text.is_empty()));

    // There's nothing to convert, but it mustn't crash
    assert!(
        merger
            .get_property(UNIT_PARAMETER_VALUE_FROM_STRING)
            .is_err()
    );
}

fn presets() {
    let reverb = apple(b"aufx", b"mrev");
    let presets = reverb.get_property(UNIT_FACTORY_PRESETS).unwrap();
    let last = presets.last().unwrap();

    reverb
        .set_property(
            UNIT_PRESENT_PRESET,
            UnitPreset {
                number: last.number,
                name: None,
            },
        )
        .unwrap();

    // Read twice, because the name belongs to whoever reads it
    for _ in 0..2 {
        assert_eq!(&reverb.get_property(UNIT_PRESENT_PRESET).unwrap(), last);
    }

    // The unit's whole state can be read and put back
    let state = reverb.get_property(UNIT_CLASS_INFO).unwrap();
    reverb.set_property(UNIT_CLASS_INFO, state).unwrap();
}

/// A low pass filter leaves low frequencies alone and turns down high ones
fn frequency_response() {
    let low_pass = apple(b"aufx", b"lpas");
    low_pass.initialize().unwrap();

    let bins = low_pass
        .translate(
            UNIT_FREQUENCY_RESPONSE,
            vec![
                FrequencyResponseBin::new(100.0),
                FrequencyResponseBin::new(15000.0),
            ],
        )
        .unwrap();
    assert_eq!(bins.len(), 2);
    assert_eq!(bins[0].frequency, 100.0);
    assert!(bins[0].magnitude.abs() < 1.0);
    assert!(bins[1].magnitude < -10.0);
}

/// The closure's samples come out of the unit, and the closure is dropped
/// with it
fn render_callback() {
    let calls = Arc::new(AtomicU32::new(0));
    let mut mixer = apple(b"aumx", b"mcmx");
    let counter = calls.clone();
    mixer
        .set_property(
            UNIT_INPUT_SET_RENDER_CALLBACK.for_element(0),
            UnitRenderCallback::new(move |render| {
                counter.fetch_add(1, Ordering::Relaxed);
                for buffer in 0..render.buffer_count() {
                    for (frame, sample) in render.samples(buffer).iter_mut().enumerate() {
                        *sample = frame as f32 * (buffer + 1) as f32 / 1000.0;
                    }
                }
            }),
        )
        .unwrap();
    full_volume(&mixer);
    mixer.initialize().unwrap();

    // The first render may fade the volume in
    render(&mut mixer, 0);
    let output = render(&mut mixer, 1);
    assert!((output[0][100] - 0.1).abs() < 1e-4);
    assert!((output[1][100] - 0.2).abs() < 1e-4);
    assert_eq!(calls.load(Ordering::Relaxed), 2);

    // Refused before they reach the unit, or by it
    let start = || Time::from_sample_time(0.0);
    let error = mixer
        .render(0, start(), FRAMES as u32, &mut [Vec::new()])
        .unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::UnsupportedFormat));
    let error = mixer
        .render(0, start(), 1 << 20, &mut vec![Vec::new(); 2])
        .unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::TooManyFrames));

    drop(mixer);
    assert_eq!(Arc::strong_count(&calls), 1);
}

/// A connection keeps its source going after the source's handle is dropped
fn connection() {
    let source = constant_mixer(0.25);
    source.initialize().unwrap();

    let mut low_pass = apple(b"aufx", b"lpas");
    low_pass
        .set_property(
            UNIT_INPUT_MAKE_CONNECTION.for_element(0),
            UnitConnection::new(&source, 0, 0),
        )
        .unwrap();
    low_pass.initialize().unwrap();
    drop(source);

    // The filter takes a moment to settle on a constant
    let last = (0..100)
        .map(|block| render(&mut low_pass, block))
        .last()
        .unwrap();
    assert!((last[0][FRAMES - 1] - 0.25).abs() < 1e-3);

    low_pass.uninitialize().unwrap();
    low_pass
        .set_property(
            UNIT_INPUT_MAKE_CONNECTION.for_element(0),
            UnitConnection::disconnect(0),
        )
        .unwrap();

    // A unit that feeds itself would never be freed
    assert!(
        low_pass
            .set_property(
                UNIT_INPUT_MAKE_CONNECTION.for_element(0),
                UnitConnection::new(&low_pass, 0, 0),
            )
            .is_err()
    );
}

/// A source can be rendered again once it's disconnected
fn disconnection() {
    let mut source = constant_mixer(0.25);
    source.initialize().unwrap();
    let filter = apple(b"aufx", b"lpas");
    let connect = |connection| {
        filter
            .set_property(UNIT_INPUT_MAKE_CONNECTION.for_element(0), connection)
            .unwrap()
    };
    let refused = |source: &mut AudioUnit| {
        let mut output = vec![Vec::new(); 2];
        let time = Time::from_sample_time(0.0);
        source
            .render(0, time, FRAMES as u32, &mut output)
            .is_err_and(|error| matches!(error.kind(), ErrorKind::WrongContext))
    };

    // Connecting it twice counts once
    connect(UnitConnection::new(&source, 0, 0));
    connect(UnitConnection::new(&source, 0, 0));
    assert!(refused(&mut source));
    connect(UnitConnection::disconnect(0));
    assert!(!refused(&mut source));

    // So does replacing it with a render callback, or dropping what it feeds
    connect(UnitConnection::new(&source, 0, 0));
    filter
        .set_property(
            UNIT_INPUT_SET_RENDER_CALLBACK.for_element(0),
            UnitRenderCallback::new(|render| render.silence()),
        )
        .unwrap();
    assert!(!refused(&mut source));
    connect(UnitConnection::new(&source, 0, 0));
    assert!(refused(&mut source));
    drop(filter);
    assert!(!refused(&mut source));
}

/// The metadata comes back as it was written, and writing `None` clears it
fn spatial_metadata() {
    // New in macOS 26
    let description = ComponentDescription::new(*b"aufc", *b"amix", *b"appl");
    if let Some(component) = AudioComponent::find(description).into_iter().next() {
        let mix = component.new_unit().unwrap();
        let read = || mix.get_property(AUDIO_MIX_SPATIAL_METADATA).unwrap();
        assert_eq!(read(), None);

        let data: Vec<u8> = (0..100).collect();
        mix.set_property(AUDIO_MIX_SPATIAL_METADATA, Some(data.clone()))
            .unwrap();
        // Each read has to leave the unit's own reference alone
        for _ in 0..10 {
            assert_eq!(read().as_ref(), Some(&data));
        }

        mix.set_property(AUDIO_MIX_SPATIAL_METADATA, None).unwrap();
        assert_eq!(read(), None);
    }

    // Uses the same number for a dictionary, which has to be an error
    let mixer = apple(b"aumx", b"3dem");
    assert!(mixer.get_property(AUDIO_MIX_SPATIAL_METADATA).is_err());
}

/// A slice plays once, then reports that it's finished
fn scheduled_slice() {
    let finished = Arc::new(AtomicU32::new(0));
    let mut player = apple(b"augn", b"sspl");
    player.initialize().unwrap();

    let counter = finished.clone();
    let slice = ScheduledAudioSlice::new(
        Some(Time::from_sample_time(0.0)),
        vec![vec![0.5; FRAMES + 10], vec![-0.5; FRAMES + 10]],
    )
    .on_completion(move || {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    player
        .set_property(SCHEDULED_PLAYER_SCHEDULE_SLICE, slice)
        .unwrap();

    // The player is stereo, so a mono slice would make it read past the end
    assert!(
        player
            .set_property(
                SCHEDULED_PLAYER_SCHEDULE_SLICE,
                ScheduledAudioSlice::new(None, vec![vec![0.5; FRAMES]]),
            )
            .is_err()
    );

    player
        .set_property(
            SCHEDULED_PLAYER_START_TIME_STAMP,
            Time::from_sample_time(-1.0),
        )
        .unwrap();

    let output = render(&mut player, 0);
    assert_eq!((output[0][0], output[1][0]), (0.5, -0.5));
    assert_eq!(finished.load(Ordering::Relaxed), 0);

    let output = render(&mut player, 1);
    assert_eq!((output[0][9], output[0][10]), (0.5, 0.0));
    render(&mut player, 2);
    assert_eq!(finished.load(Ordering::Relaxed), 1);
}

/// Plays one of the system sounds
fn file_player() {
    assert!(AudioFile::open("/there is no such file.wav").is_err());

    let file = AudioFile::open("/System/Library/Sounds/Ping.aiff").unwrap();
    let frames = file.frames().unwrap() as u32;
    assert!(frames > 0);

    let mut player = apple(b"augn", b"afpl");
    player.initialize().unwrap();
    player
        .set_property(FILE_PLAYER_FILE_IDS, vec![file.clone()])
        .unwrap();

    // The player has to keep the file open by itself after this
    player
        .set_property(
            FILE_PLAYER_FILE_REGION,
            ScheduledFileRegion::new(file, frames),
        )
        .unwrap();
    player.set_property(FILE_PLAYER_PRIME, 0).unwrap();
    player
        .set_property(
            SCHEDULED_PLAYER_START_TIME_STAMP,
            Time::from_sample_time(-1.0),
        )
        .unwrap();

    let peak = (0..100)
        .flat_map(|block| render(&mut player, block).swap_remove(0))
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    assert!(peak > 0.01, "the file played back silent");
}

/// All three kinds of listener work on units too
fn listeners() {
    let mixer = apple(b"aumx", b"mcmx");
    let set = |frames: u32| {
        mixer
            .set_property(UNIT_MAXIMUM_FRAMES_PER_SLICE, frames)
            .unwrap()
    };

    let listener = mixer.add_listener(UNIT_MAXIMUM_FRAMES_PER_SLICE).unwrap();
    let stateless = mixer
        .add_stateless_listener(UNIT_MAXIMUM_FRAMES_PER_SLICE)
        .unwrap();
    let latest = Arc::new(AtomicU32::new(0));
    let sink = latest.clone();
    let callback = mixer
        .add_listener_with(UNIT_MAXIMUM_FRAMES_PER_SLICE, move |frames| {
            sink.store(frames.unwrap(), Ordering::Relaxed);
        })
        .unwrap();
    assert!(listener.latest().is_none());
    assert!(stateless.latest().is_none());

    set(2048);
    set(1024);
    assert_eq!(listener.all_since_last_check(), [2048, 1024]);
    assert_eq!(stateless.changes_since_last_check(), 2);
    assert_eq!(latest.load(Ordering::Relaxed), 1024);

    // Removing one leaves the others listening
    drop(callback);
    set(512);
    assert_eq!(latest.load(Ordering::Relaxed), 1024);
    assert_eq!(listener.latest(), Some(512));

    // A listener can outlive its unit
    drop(mixer);
    stateless.latest();
    assert!(
        stateless
            .block_for_duration(Duration::from_millis(50))
            .is_err()
    );
}
