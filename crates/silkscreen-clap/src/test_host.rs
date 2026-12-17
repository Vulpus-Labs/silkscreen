//! A minimal clack host for plugins' tests (feature `test-host`): load a
//! [`SilkscreenPlugin`] in-process, as a DAW would, with handlers that
//! accept every request and do nothing, bar recording params rescans
//! ([`rescans`]).
//!
//! To run audio: [`run`] and [`run_instrument`] activate, process one
//! block and deactivate; [`Running`] keeps the plugin active for several
//! blocks. [`param`] and [`param_events`] build param changes by CLAP id
//! and sample time, and [`value`] reads a param as the host sees it.

use clack_extensions::params::{
    HostParams, HostParamsImplMainThread, HostParamsImplShared, ParamClearFlags, ParamRescanFlags,
    PluginParams,
};
use clack_host::events::event_types::ParamValueEvent;
use clack_host::events::spaces::CoreEventSpace;
use clack_host::factory::plugin::PluginFactory;
use clack_host::prelude::*;
use clack_host::utils::Cookie;
use clack_plugin::entry::SinglePluginEntry;

use crate::{Clap, SilkscreenPlugin};

/// The host's handler types.
#[derive(Debug)]
pub struct Host;

#[derive(Debug)]
pub struct HostShared;

#[derive(Debug, Default)]
pub struct HostMain {
    /// Every `params.rescan` the plugin asked for, in order.
    rescans: Vec<ParamRescanFlags>,
}

#[derive(Debug)]
pub struct HostAudio;

impl SharedHandler<'_> for HostShared {
    fn request_restart(&self) {}
    fn request_process(&self) {}
    fn request_callback(&self) {}
}

impl AudioProcessorHandler<'_> for HostAudio {}

impl MainThreadHandler<'_> for HostMain {}

impl HostParamsImplShared for HostShared {
    fn request_flush(&self) {}
}

impl HostParamsImplMainThread for HostMain {
    fn rescan(&mut self, flags: ParamRescanFlags) {
        self.rescans.push(flags);
    }

    fn clear(&mut self, _param_id: ClapId, _flags: ParamClearFlags) {}
}

impl HostHandlers for Host {
    type Shared<'a> = HostShared;
    type MainThread<'a> = HostMain;
    type AudioProcessor<'a> = HostAudio;

    fn declare_extensions(builder: &mut HostExtensions<Self>, _shared: &Self::Shared<'_>) {
        builder.register::<HostParams>();
    }
}

/// Every `params.rescan` `plugin` has asked for, in order.
pub fn rescans(plugin: &PluginInstance<Host>) -> Vec<ParamRescanFlags> {
    plugin.access_handler(|h| h.rescans.clone())
}

/// Plugin `P`'s entry and an instance of its one plugin. Keep the entry
/// alive as long as the instance.
///
/// # Panics
/// If the plugin fails to load or instantiate.
pub fn load<P: SilkscreenPlugin>() -> (PluginEntry, PluginInstance<Host>) {
    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<Clap<P>>>(c"")
        .expect("the plugin's entry loads");
    let plugin = instantiate(&entry);
    (entry, plugin)
}

/// An instance of `entry`'s first plugin, for a test or a smoke run that
/// loaded the entry itself (from a bundle).
///
/// # Panics
/// If the entry has no plugin, or it fails to instantiate.
pub fn instantiate(entry: &PluginEntry) -> PluginInstance<Host> {
    let info = HostInfo::new("silkscreen-test", "", "", "").expect("host info");
    let descriptor = entry
        .get_factory::<PluginFactory>()
        .expect("a plugin factory")
        .plugin_descriptor(0)
        .expect("a plugin");
    let id = descriptor.id().expect("a plugin id").to_owned();
    PluginInstance::<Host>::new(|()| HostShared, |_| HostMain::default(), entry, &id, &info)
        .expect("the plugin instantiates")
}

/// A param change at sample `time` in the block; `id` is the param's CLAP
/// id (the `ParamSpec`'s `id`), `value` is in the param's plain units.
pub fn param(time: u32, id: u32, value: f64) -> ParamValueEvent {
    ParamValueEvent::new(
        time,
        ClapId::new(id),
        Pckn::match_all(),
        value,
        Cookie::empty(),
    )
}

/// A buffer of param changes, each `(time, id, value)` as for [`param`].
pub fn param_events(changes: &[(u32, u32, f64)]) -> EventBuffer {
    let mut buffer = EventBuffer::new();
    for &(time, id, value) in changes {
        buffer.push(&param(time, id, value));
    }
    buffer
}

/// The value the host reads for param `id` (CLAP id), in plain units.
///
/// # Panics
/// If the plugin has no params extension or no param with that id.
pub fn value(plugin: &mut PluginInstance<Host>, id: u32) -> f64 {
    let mut handle = plugin.plugin_handle();
    let params = handle
        .get_extension::<PluginParams>()
        .expect("the plugin has a params extension");
    params
        .get_value(&mut handle, ClapId::new(id))
        .unwrap_or_else(|| panic!("the plugin has no param with CLAP id {id}"))
}

/// The ids of every param `plugin` declares.
fn param_ids(plugin: &mut PluginInstance<Host>) -> Vec<u32> {
    let mut handle = plugin.plugin_handle();
    let Some(params) = handle.get_extension::<PluginParams>() else {
        return Vec::new();
    };
    let mut buf = clack_extensions::params::ParamInfoBuffer::new();
    let mut ids = Vec::new();
    for i in 0..params.count(&mut handle) {
        if let Some(info) = params.get_info(&mut handle, i, &mut buf) {
            ids.push(info.id.get());
        }
    }
    ids
}

/// One processed block: every connected output port's two channels, and
/// the events the plugin sent the host.
#[derive(Debug)]
pub struct Block {
    /// `[left, right]` of each connected output port; the main port first.
    pub ports: Vec<[Vec<f32>; 2]>,
    /// The output events (param edits the plugin reports, notes it emits).
    pub events: EventBuffer,
}

impl Block {
    /// The main port's left channel.
    pub fn left(&self) -> &[f32] {
        &self.ports[0][0]
    }

    /// The main port's right channel.
    pub fn right(&self) -> &[f32] {
        &self.ports[0][1]
    }

    /// The main port's channels, consuming the block.
    pub fn into_main(mut self) -> (Vec<f32>, Vec<f32>) {
        let [left, right] = self.ports.swap_remove(0);
        (left, right)
    }
}

/// A plugin activated and processing, to run several blocks without
/// deactivating in between (state carried from one to the next, latency
/// measured over many).
///
/// It does not borrow the plugin, so the test can read params, save or
/// load state, or flush events on the plugin while it runs; pass the
/// plugin to [`Running::stop`] to end it. There is no deactivating
/// `Drop`, as `Drop` has no plugin to deactivate. Dropping a `Running`
/// that was not stopped panics (unless the thread is already panicking),
/// because the plugin would stay active and the next activation would
/// fail confusingly.
///
/// Each block allocates its port buffers, so a test that counts
/// allocations in `process` keeps its own buffers instead.
#[must_use = "call `stop` to deactivate the plugin"]
pub struct Running {
    processor: Option<StartedPluginAudioProcessor<Host>>,
    max_frames: usize,
    out_ports: usize,
    params: Vec<u32>,
}

impl Running {
    /// Activates `plugin` at `rate` for blocks of up to `max_frames` and
    /// starts processing. One output port is connected; see
    /// [`Running::with_output_ports`].
    ///
    /// # Panics
    /// If `max_frames` is 0, or the plugin fails to activate (it already
    /// is, say).
    pub fn start(plugin: &mut PluginInstance<Host>, rate: f64, max_frames: usize) -> Self {
        assert!(max_frames > 0, "max_frames must be at least 1");
        let params = param_ids(plugin);
        let config = PluginAudioConfiguration {
            sample_rate: rate,
            min_frames_count: 1,
            max_frames_count: max_frames as u32,
        };
        let processor = plugin
            .activate(|_, _| HostAudio, config)
            .expect("the plugin activates (is it still active from an earlier run?)");
        Self {
            processor: Some(processor.start_processing().expect("processing starts")),
            max_frames,
            out_ports: 1,
            params,
        }
    }

    /// Connects `n` stereo output ports (the main one and `n - 1` extra,
    /// the plugin's `OUTPUT_PORTS` in order), each handed to the plugin
    /// pre-filled with zeros.
    ///
    /// # Panics
    /// If `n` is 0.
    pub fn with_output_ports(mut self, n: usize) -> Self {
        assert!(n > 0, "a block needs at least the main output port");
        self.out_ports = n;
        self
    }

    /// One block of `left` and `right` as the audio input, with `events`
    /// at their sample times.
    ///
    /// # Panics
    /// If `left` and `right` differ in length, the block is empty or longer
    /// than the `max_frames` given to [`Running::start`], or `events` sets a
    /// param id the plugin does not have.
    pub fn block(&mut self, events: &EventBuffer, left: &[f32], right: &[f32]) -> Block {
        assert_eq!(
            left.len(),
            right.len(),
            "left has {} samples and right {}; a block's channels must match",
            left.len(),
            right.len()
        );
        self.process(left.len(), events, Some((left, right)))
    }

    /// One block of `frames` with no audio input, as an instrument is
    /// run.
    ///
    /// # Panics
    /// As [`Running::block`], bar the channels' lengths.
    pub fn instrument_block(&mut self, frames: usize, events: &EventBuffer) -> Block {
        self.process(frames, events, None)
    }

    fn process(
        &mut self,
        frames: usize,
        events: &EventBuffer,
        input: Option<(&[f32], &[f32])>,
    ) -> Block {
        assert!(frames > 0, "a block needs at least one frame");
        assert!(
            frames <= self.max_frames,
            "a block of {frames} frames is longer than the {} the plugin was activated for",
            self.max_frames
        );
        for event in events {
            if let Some(CoreEventSpace::ParamValue(change)) = event.as_core_event() {
                let id = change.param_id().map_or(u32::MAX, ClapId::get);
                assert!(
                    self.params.contains(&id),
                    "a param event names CLAP id {id}, which the plugin does not have (it has {:?})",
                    self.params
                );
            }
        }
        let processor = self
            .processor
            .as_mut()
            .expect("the run has not been stopped");
        let mut out_bufs: Vec<[Vec<f32>; 2]> = (0..self.out_ports)
            .map(|_| [vec![0f32; frames], vec![0f32; frames]])
            .collect();
        let mut in_bufs = input.map(|(l, r)| [l.to_vec(), r.to_vec()]);
        let mut in_ports = AudioPorts::with_capacity(2, 1);
        let mut out_ports = AudioPorts::with_capacity(2 * self.out_ports, self.out_ports);
        let ins = match in_bufs.as_mut() {
            Some(bufs) => in_ports.with_input_buffers([AudioPortBuffer {
                channels: AudioPortBufferType::f32_input_only(
                    bufs.iter_mut().map(InputChannel::variable),
                ),
                latency: 0,
            }]),
            None => InputAudioBuffers::empty(),
        };
        let mut outs =
            out_ports.with_output_buffers(out_bufs.iter_mut().map(|pair| AudioPortBuffer {
                channels: AudioPortBufferType::f32_output_only(
                    pair.iter_mut().map(Vec::as_mut_slice),
                ),
                latency: 0,
            }));
        let mut output = EventBuffer::new();
        processor
            .process(
                &ins,
                &mut outs,
                &events.as_input(),
                &mut output.as_output(),
                None,
                None,
            )
            .expect("the plugin processes");
        Block {
            ports: out_bufs,
            events: output,
        }
    }

    /// Stops processing and deactivates `plugin`, which must be the one
    /// this run started on. It can be activated again afterwards.
    pub fn stop(mut self, plugin: &mut PluginInstance<Host>) {
        let processor = self.processor.take().expect("the run has not been stopped");
        plugin.deactivate(processor.stop_processing());
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        assert!(
            self.processor.is_none() || std::thread::panicking(),
            "a test_host::Running was dropped without `stop`, leaving the plugin active"
        );
    }
}

/// Activates `plugin` at `rate`, processes `left` and `right` as one block
/// with `events`, deactivates: the two output channels.
///
/// # Panics
/// As [`Running::block`].
pub fn run(
    plugin: &mut PluginInstance<Host>,
    rate: f64,
    events: &EventBuffer,
    left: &[f32],
    right: &[f32],
) -> (Vec<f32>, Vec<f32>) {
    let mut running = Running::start(plugin, rate, left.len().max(1));
    let block = running.block(events, left, right);
    running.stop(plugin);
    block.into_main()
}

/// As [`run`] for an instrument: `frames` of output, no input.
///
/// # Panics
/// As [`Running::instrument_block`].
pub fn run_instrument(
    plugin: &mut PluginInstance<Host>,
    rate: f64,
    frames: usize,
    events: &EventBuffer,
) -> (Vec<f32>, Vec<f32>) {
    let mut running = Running::start(plugin, rate, frames.max(1));
    let block = running.instrument_block(frames, events);
    running.stop(plugin);
    block.into_main()
}
