//! Extra output ports (design/hosts.md): a plugin that declares them reports
//! them after `main`, its engine sees their channels after the main pair's
//! whether or not the host connects them, and `process` never allocates.

use std::ffi::CStr;

use silkscreen::PluginUi;
use silkscreen_bridge::testing::{CountingAllocator, with_allocations};
use silkscreen_bridge::{Engine, ParamIndex};
use silkscreen_clap::test_host::{self, HostAudio};
use silkscreen_clap::{SilkscreenPlugin, features};

use clack_extensions::audio_ports::{AudioPortFlags, AudioPortInfoBuffer, PluginAudioPorts};
use clack_host::prelude::*;
use tone_plugin::TonePlugin;

#[global_allocator]
static ALLOC: CountingAllocator = CountingAllocator;

const FRAMES: usize = 256;

/// Writes `k + 1` into channel `k`, and records how many it was handed.
struct Counting {
    channels: usize,
}

impl Engine for Counting {
    fn set_param(&mut self, _: ParamIndex, _: f32) {}

    fn process(&mut self, channels: &mut [&mut [f32]]) {
        self.channels = channels.len();
        for (k, c) in channels.iter_mut().enumerate() {
            c.fill(k as f32 + 1.0);
        }
    }
}

struct Ports;

impl SilkscreenPlugin for Ports {
    const ID: &'static str = "com.example.silkscreen.ports";
    const NAME: &'static str = "silkscreen Ports";
    const VERSION: &'static str = "0";
    const FEATURES: &'static [&'static CStr] = &[features::INSTRUMENT];
    const AUDIO_INPUT: bool = false;
    const OUTPUT_PORTS: &'static [&'static str] = &["kick", "snare"];
    const UI: PluginUi = tone::UI;

    type Engine = Counting;

    fn engine(_: f32, _: u32) -> Counting {
        Counting { channels: 0 }
    }
}

/// The output ports' names and whether each is flagged main.
fn ports<P: SilkscreenPlugin>() -> Vec<(String, bool)> {
    let (_entry, mut plugin) = test_host::load::<P>();
    let mut handle = plugin.plugin_handle();
    let ext = handle.get_extension::<PluginAudioPorts>().unwrap();
    assert_eq!(ext.count(&mut handle, true), 0, "no input");
    let mut buf = AudioPortInfoBuffer::new();
    (0..ext.count(&mut handle, false))
        .map(|i| {
            let info = ext.get(&mut handle, i, false, &mut buf).unwrap();
            assert_eq!(info.id, ClapId::new(i));
            assert_eq!(info.channel_count, 2);
            (
                String::from_utf8_lossy(info.name).into_owned(),
                info.flags.contains(AudioPortFlags::IS_MAIN),
            )
        })
        .collect()
}

#[test]
fn extra_ports_are_reported_after_main() {
    assert_eq!(ports::<TonePlugin>(), [("main".to_owned(), true)]);
    assert_eq!(
        ports::<Ports>(),
        [
            ("main".to_owned(), true),
            ("kick".to_owned(), false),
            ("snare".to_owned(), false),
        ]
    );
}

/// One block with `connected` stereo output ports, each pre-filled with
/// junk; their channels, and the allocations made inside `process`.
fn run(connected: usize) -> (Vec<[Vec<f32>; 2]>, usize) {
    let (_entry, mut plugin) = test_host::load::<Ports>();
    let config = PluginAudioConfiguration {
        sample_rate: 48_000.0,
        min_frames_count: 1,
        max_frames_count: FRAMES as u32,
    };
    let processor = plugin.activate(|_, _| HostAudio, config).unwrap();
    let mut processor = processor.start_processing().unwrap();
    let mut bufs: Vec<[Vec<f32>; 2]> = (0..connected)
        .map(|_| [vec![9.0; FRAMES], vec![9.0; FRAMES]])
        .collect();
    let mut out_ports = AudioPorts::with_capacity(2 * connected, connected);
    let ins = InputAudioBuffers::empty();
    let mut outs = out_ports.with_output_buffers(bufs.iter_mut().map(|pair| AudioPortBuffer {
        channels: AudioPortBufferType::f32_output_only(pair.iter_mut().map(Vec::as_mut_slice)),
        latency: 0,
    }));
    let events = EventBuffer::new();
    let mut output = EventBuffer::with_capacity(64);
    let input = events.as_input();
    let mut out = output.as_output();
    let (result, n) =
        with_allocations(|| processor.process(&ins, &mut outs, &input, &mut out, None, None));
    result.unwrap();
    plugin.deactivate(processor.stop_processing());
    (bufs, n)
}

#[test]
fn the_engine_sees_every_ports_channels_after_the_main_pair() {
    let (bufs, allocs) = run(3);
    assert_eq!(allocs, 0, "process allocated");
    for (p, pair) in bufs.iter().enumerate() {
        for (c, channel) in pair.iter().enumerate() {
            let want = (2 * p + c) as f32 + 1.0;
            assert!(channel.iter().all(|&x| x == want), "port {p} channel {c}");
        }
    }
}

#[test]
fn with_only_main_connected_main_is_as_before() {
    let (bufs, allocs) = run(1);
    assert_eq!(allocs, 0, "process allocated");
    assert!(bufs[0][0].iter().all(|&x| x == 1.0));
    assert!(bufs[0][1].iter().all(|&x| x == 2.0));
}
