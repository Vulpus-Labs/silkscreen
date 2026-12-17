//! Load the plugin in-process through clack-host, as a DAW would.

use clack_extensions::audio_ports::{AudioPortInfoBuffer, PluginAudioPorts};
use clack_host::factory::plugin::PluginFactory;
use clack_host::prelude::*;
use clack_plugin::entry::SinglePluginEntry;
use gain_plugin::GainPlugin;
use silkscreen_clap::Clap;
use silkscreen_clap::test_host::{self, Host};

const FRAMES: usize = 64;

fn load() -> (PluginEntry, PluginInstance<Host>) {
    test_host::load::<GainPlugin>()
}

/// Activate, run one block of `input` through, deactivate; returns the
/// output.
fn run_block(plugin: &mut PluginInstance<Host>, input: &[[f32; FRAMES]; 2]) -> [[f32; FRAMES]; 2] {
    let (left, right) = test_host::run(plugin, 48_000.0, &EventBuffer::new(), &input[0], &input[1]);
    [left.try_into().unwrap(), right.try_into().unwrap()]
}

#[test]
fn descriptor_and_ports() {
    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<Clap<GainPlugin>>>(c"").unwrap();
    let descriptor = entry
        .get_factory::<PluginFactory>()
        .unwrap()
        .plugin_descriptor(0)
        .unwrap();
    assert_eq!(
        descriptor.id().unwrap().to_bytes(),
        b"com.example.silkscreen.gain"
    );
    assert_eq!(descriptor.name().unwrap().to_bytes(), b"silkscreen Gain");
    assert_eq!(descriptor.vendor().unwrap().to_bytes(), b"Example Audio");
    let features: Vec<_> = descriptor
        .features()
        .map(std::ffi::CStr::to_bytes)
        .collect();
    assert_eq!(features, [&b"audio-effect"[..], &b"stereo"[..]]);

    let (_entry, mut plugin) = load();
    let mut handle = plugin.plugin_handle();
    let ports = handle.get_extension::<PluginAudioPorts>().unwrap();
    assert_eq!(ports.count(&mut handle, true), 1);
    assert_eq!(ports.count(&mut handle, false), 1);
    let mut buf = AudioPortInfoBuffer::new();
    let out = ports.get(&mut handle, 0, false, &mut buf).unwrap();
    assert_eq!(out.channel_count, 2);
}

#[test]
fn passes_audio_at_unity_by_default() {
    let (_entry, mut plugin) = load();
    let mut input = [[0f32; FRAMES]; 2];
    for (i, s) in input[0].iter_mut().enumerate() {
        *s = (i as f32 * 0.1).sin();
    }
    input[1] = input[0].map(|s| -s);
    let output = run_block(&mut plugin, &input);
    assert_eq!(output, input);
}

#[test]
fn survives_repeated_activation() {
    // The bridge's engine end moves into the processor on activate and back
    // on deactivate; a second activation must find it again.
    let (_entry, mut plugin) = load();
    let input = [[0.5f32; FRAMES]; 2];
    for _ in 0..3 {
        assert_eq!(run_block(&mut plugin, &input), input);
    }
}
