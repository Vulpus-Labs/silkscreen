//! The test host's own behaviour (`silkscreen_clap::test_host`): running
//! blocks, keeping state between them, and refusing a test's mistakes.

use clack_host::prelude::*;
use gain_plugin::GainPlugin;
use silkscreen_clap::test_host::{self, Running, param, param_events, run, value};

const GAIN: u32 = 1;
const RATE: f64 = 48_000.0;

fn load() -> (PluginEntry, PluginInstance<test_host::Host>) {
    test_host::load::<GainPlugin>()
}

#[test]
fn a_block_returns_the_processed_channels() {
    let (_entry, mut plugin) = load();
    let l: Vec<f32> = (0..64).map(|i| i as f32 / 64.0).collect();
    let r: Vec<f32> = l.iter().map(|x| -x).collect();
    let (out_l, out_r) = run(&mut plugin, RATE, &EventBuffer::new(), &l, &r);
    assert_eq!((out_l, out_r), (l, r));
}

#[test]
fn param_events_reach_the_plugin_and_are_read_back() {
    let (_entry, mut plugin) = load();
    assert_eq!(value(&mut plugin, GAIN), 0.0);
    let ones = vec![1f32; 4800];
    let events = param_events(&[(0, GAIN, -6.0)]);
    run(&mut plugin, RATE, &events, &ones, &ones);
    assert_eq!(value(&mut plugin, GAIN), -6.0);
    let mut one = EventBuffer::new();
    one.push(&param(0, GAIN, 3.0));
    run(&mut plugin, RATE, &one, &ones, &ones);
    assert_eq!(value(&mut plugin, GAIN), 3.0);
}

#[test]
fn two_blocks_in_a_row_keep_state() {
    let (_entry, mut plugin) = load();
    let ones = [1f32; 480];
    let mut running = Running::start(&mut plugin, RATE, 480);
    // A 20 ms glide towards -60 dB: 10 ms leaves it unfinished.
    let first = running.block(&param_events(&[(0, GAIN, -60.0)]), &ones, &ones);
    let second = running.block(&EventBuffer::new(), &ones, &ones);
    running.stop(&mut plugin);

    let end = first.left()[479];
    let start = second.left()[0];
    assert!(end > 0.05, "the glide is unfinished after one block: {end}");
    assert!(
        (start - end).abs() < 0.05,
        "the second block carries on from {end}, not {start}"
    );
    assert!(second.left()[479] < end, "and keeps gliding down");
    // A fresh activation would start at the new value instead.
    let (fresh, _) = run(&mut plugin, RATE, &EventBuffer::new(), &ones, &ones);
    assert!(fresh[0] < 0.01, "{}", fresh[0]);
}

#[test]
fn the_plugin_activates_again_after_a_run_stops() {
    let (_entry, mut plugin) = load();
    let ones = [1f32; 64];
    for _ in 0..3 {
        let mut running = Running::start(&mut plugin, RATE, 64);
        let block = running.block(&EventBuffer::new(), &ones, &ones);
        running.stop(&mut plugin);
        assert_eq!(block.left(), ones);
    }
}

#[test]
fn the_plugin_can_be_read_while_running() {
    let (_entry, mut plugin) = load();
    let ones = [1f32; 64];
    let mut running = Running::start(&mut plugin, RATE, 64);
    running.block(&param_events(&[(0, GAIN, 6.0)]), &ones, &ones);
    assert_eq!(value(&mut plugin, GAIN), 6.0);
    running.stop(&mut plugin);
}

#[test]
fn a_block_can_be_shorter_than_the_maximum() {
    let (_entry, mut plugin) = load();
    let mut running = Running::start(&mut plugin, RATE, 256);
    let block = running.block(&EventBuffer::new(), &[1.0; 10], &[1.0; 10]);
    running.stop(&mut plugin);
    assert_eq!(block.left().len(), 10);
    assert!(block.events.is_empty());
}

#[test]
#[should_panic(expected = "a block's channels must match")]
fn channels_of_different_lengths_panic() {
    let (_entry, mut plugin) = load();
    run(&mut plugin, RATE, &EventBuffer::new(), &[0.0; 4], &[0.0; 5]);
}

#[test]
#[should_panic(expected = "longer than the 8 the plugin was activated for")]
fn a_block_longer_than_the_activation_panics() {
    let (_entry, mut plugin) = load();
    let mut running = Running::start(&mut plugin, RATE, 8);
    running.block(&EventBuffer::new(), &[0.0; 9], &[0.0; 9]);
    running.stop(&mut plugin);
}

#[test]
#[should_panic(expected = "names CLAP id 77")]
fn an_event_for_an_unknown_param_panics() {
    let (_entry, mut plugin) = load();
    run(
        &mut plugin,
        RATE,
        &param_events(&[(0, 77, 1.0)]),
        &[0.0; 4],
        &[0.0; 4],
    );
}

#[test]
#[should_panic(expected = "no param with CLAP id 77")]
fn reading_an_unknown_param_panics() {
    let (_entry, mut plugin) = load();
    value(&mut plugin, 77);
}

#[test]
#[should_panic(expected = "dropped without `stop`")]
fn dropping_a_run_without_stopping_panics() {
    let (_entry, mut plugin) = load();
    let _running = Running::start(&mut plugin, RATE, 8);
}
