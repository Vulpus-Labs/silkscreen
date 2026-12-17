//! The test host with an instrument and extra output ports
//! (`silkscreen_clap::test_host`).

use std::ffi::CStr;

use clack_host::events::event_types::NoteOnEvent;
use clack_host::prelude::*;
use silkscreen::PluginUi;
use silkscreen_bridge::{Engine, ParamIndex};
use silkscreen_clap::test_host::{self, Running, run_instrument};
use silkscreen_clap::{SilkscreenPlugin, features};
use tone_plugin::TonePlugin;

#[test]
fn an_instrument_runs_without_input() {
    let (_entry, mut plugin) = test_host::load::<TonePlugin>();
    let mut events = EventBuffer::new();
    events.push(&NoteOnEvent::new(
        100,
        Pckn::new(0u16, 0u16, 69u16, clack_host::events::Match::All),
        1.0,
    ));
    let (left, right) = run_instrument(&mut plugin, 48_000.0, 2000, &events);
    assert_eq!((left.len(), right.len()), (2000, 2000));
    assert!(left[..100].iter().all(|&s| s == 0.0));
    assert!(left[100..].iter().any(|s| s.abs() > 0.01));
}

/// Writes `k + 1` into channel `k`.
struct Counting;

impl Engine for Counting {
    fn set_param(&mut self, _: ParamIndex, _: f32) {}

    fn process(&mut self, channels: &mut [&mut [f32]]) {
        for (k, c) in channels.iter_mut().enumerate() {
            c.fill(k as f32 + 1.0);
        }
    }
}

struct Ports;

impl SilkscreenPlugin for Ports {
    const ID: &'static str = "com.example.silkscreen.test-host-ports";
    const NAME: &'static str = "silkscreen test-host ports";
    const VERSION: &'static str = "0";
    const FEATURES: &'static [&'static CStr] = &[features::INSTRUMENT];
    const AUDIO_INPUT: bool = false;
    const OUTPUT_PORTS: &'static [&'static str] = &["kick", "snare"];
    const UI: PluginUi = tone::UI;

    type Engine = Counting;

    fn engine(_: f32, _: u32) -> Counting {
        Counting
    }
}

#[test]
fn extra_output_ports_are_read_after_the_main_one() {
    let (_entry, mut plugin) = test_host::load::<Ports>();
    let mut running = Running::start(&mut plugin, 48_000.0, 32).with_output_ports(3);
    let block = running.instrument_block(32, &EventBuffer::new());
    running.stop(&mut plugin);
    assert_eq!(block.ports.len(), 3);
    for (p, pair) in block.ports.iter().enumerate() {
        for (c, channel) in pair.iter().enumerate() {
            let want = (2 * p + c) as f32 + 1.0;
            assert!(channel.iter().all(|&x| x == want), "port {p} channel {c}");
        }
    }
}
