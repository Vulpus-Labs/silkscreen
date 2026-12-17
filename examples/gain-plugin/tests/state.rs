//! The state extension, through clack-host: save, mutate, load. Includes
//! the editor zoom set through the gui extension.

use clack_extensions::gui::{GuiSize, PluginGui};
use clack_extensions::params::ParamRescanFlags;
use clack_extensions::state::PluginState;
use clack_host::prelude::*;
use gain_plugin::GainPlugin;
use silkscreen_clap::test_host::{self, Host, Running};

const GAIN_ID: u32 = 1;
const FRAMES: usize = 4800;

fn load() -> (PluginEntry, PluginInstance<Host>) {
    test_host::load::<GainPlugin>()
}

fn amp(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

fn ones() -> Vec<f32> {
    vec![1f32; FRAMES]
}

/// One activate/process/deactivate cycle; the last output sample.
fn run(plugin: &mut PluginInstance<Host>, events: &EventBuffer) -> f32 {
    let (left, _) = test_host::run(plugin, 48_000.0, events, &ones(), &ones());
    left[FRAMES - 1]
}

fn automate(plugin: &mut PluginInstance<Host>, db: f64) {
    run(plugin, &test_host::param_events(&[(0, GAIN_ID, db)]));
}

fn save(plugin: &mut PluginInstance<Host>) -> Vec<u8> {
    let mut handle = plugin.plugin_handle();
    let state = handle.get_extension::<PluginState>().unwrap();
    let mut bytes = Vec::new();
    state.save(&mut handle, &mut bytes).unwrap();
    bytes
}

fn restore(plugin: &mut PluginInstance<Host>, bytes: &[u8]) -> bool {
    let mut handle = plugin.plugin_handle();
    let state = handle.get_extension::<PluginState>().unwrap();
    state.load(&mut handle, &mut &bytes[..]).is_ok()
}

fn gain(plugin: &mut PluginInstance<Host>) -> f64 {
    test_host::value(plugin, GAIN_ID)
}

#[test]
fn save_mutate_load_restores_model_and_audio() {
    let (_entry, mut plugin) = load();
    automate(&mut plugin, -6.0);
    let saved = save(&mut plugin);

    automate(&mut plugin, 6.0);
    assert_eq!(gain(&mut plugin), 6.0);

    assert!(restore(&mut plugin, &saved));
    assert_eq!(gain(&mut plugin), -6.0);
    // Loaded while inactive: the next activation starts at it, no glide.
    let last = run(&mut plugin, &EventBuffer::new());
    assert!((last - amp(-6.0)).abs() < 1e-4, "{last}");
}

#[test]
fn a_fresh_instance_loads_another_ones_state() {
    let (_entry, mut a) = load();
    automate(&mut a, -12.0);
    let saved = save(&mut a);

    let (_entry, mut b) = load();
    assert!(restore(&mut b, &saved));
    assert_eq!(gain(&mut b), -12.0);
    // The host re-reads the values the load changed (clap-validator's
    // state-reproducibility tests).
    assert_eq!(test_host::rescans(&b), [ParamRescanFlags::VALUES]);
    let last = run(&mut b, &EventBuffer::new());
    assert!((last - amp(-12.0)).abs() < 1e-4, "{last}");
}

#[test]
fn loading_while_active_reaches_the_engine_without_echo() {
    let (_entry, mut plugin) = load();
    let saved = save(&mut plugin); // the default, 0 dB
    automate(&mut plugin, -20.0);

    let mut running = Running::start(&mut plugin, 48_000.0, FRAMES);
    let left = running
        .block(&EventBuffer::new(), &ones(), &ones())
        .into_main()
        .0;
    assert!((left[FRAMES - 1] - amp(-20.0)).abs() < 1e-4);

    assert!(restore(&mut plugin, &saved));
    assert_eq!(gain(&mut plugin), 0.0);
    let block = running.block(&EventBuffer::new(), &ones(), &ones());
    let (left, output) = (&block.ports[0][0], block.events);
    // Applied like any change: a 20 ms glide, settled within the block.
    assert!(
        (left[FRAMES - 1] - 1.0).abs() < 1e-2,
        "{}",
        left[FRAMES - 1]
    );
    assert_eq!(
        output.len(),
        0,
        "the host chose this state; it isn't told of it as edits"
    );
    running.stop(&mut plugin);
}

#[test]
fn malformed_state_is_refused_and_changes_nothing() {
    let (_entry, mut plugin) = load();
    automate(&mut plugin, -6.0);
    let mut saved = save(&mut plugin);
    assert!(!restore(&mut plugin, b"not ours"));
    assert!(!restore(&mut plugin, &saved[..saved.len() - 2]));
    saved[4] = 99; // a version from the future
    assert!(!restore(&mut plugin, &saved));
    assert_eq!(gain(&mut plugin), -6.0);
    assert!(test_host::rescans(&plugin).is_empty());
}

fn gui_size(plugin: &mut PluginInstance<Host>) -> GuiSize {
    let mut handle = plugin.plugin_handle();
    let gui = handle.get_extension::<PluginGui>().unwrap();
    gui.get_size(&mut handle).unwrap()
}

#[test]
fn zoom_is_resizable_snapped_and_saved() {
    let (_entry, mut a) = load();
    let base = gui_size(&mut a);
    let scaled = |z: f32| GuiSize {
        width: (base.width as f32 * z).round() as u32,
        height: (base.height as f32 * z).round() as u32,
    };
    {
        let mut handle = a.plugin_handle();
        let gui = handle.get_extension::<PluginGui>().unwrap();
        assert!(gui.can_resize(&mut handle));
        // A drag to roughly 140% snaps to 150%.
        let adjusted = gui.adjust_size(&mut handle, scaled(1.4)).unwrap();
        assert_eq!(adjusted, scaled(1.5));
        gui.set_size(&mut handle, adjusted).unwrap();
    }
    assert_eq!(gui_size(&mut a), scaled(1.5));
    let saved = save(&mut a);

    let (_entry, mut b) = load();
    assert_eq!(gui_size(&mut b), base);
    assert!(restore(&mut b, &saved));
    assert_eq!(gui_size(&mut b), scaled(1.5), "zoom survives save/load");
}
