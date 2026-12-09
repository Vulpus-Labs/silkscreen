//! The audio-thread half of the plugin.

use std::ops::Bound;
use std::sync::atomic::Ordering;

use clack_plugin::prelude::*;
use silkscreen::bridge::{DenormalGuard, Engine, EngineEvent, EngineSide};

use crate::licence::Gated;
use crate::link::Link;
use crate::{MAX_OUTPUT_PORTS, MainThread, Shared, SilkscreenPlugin, notes, params, transport};

/// The most channels an engine is handed: the main pair and two for each
/// extra output port.
const MAX_CHANNELS: usize = 2 + 2 * MAX_OUTPUT_PORTS;

pub struct Processor<'a, P: SilkscreenPlugin> {
    /// The plugin's engine, behind the soft lock if it is licensed.
    engine: Gated<P::Engine>,
    link: Option<Link>,
    shared: &'a Shared<P>,
    /// Channels for the outputs the host leaves out, when the plugin has
    /// extra ports: `max_frames` samples each, enough for all of them.
    scratch: Vec<f32>,
    max_frames: usize,
}

impl<P: SilkscreenPlugin> Processor<'_, P> {
    /// Apply everything the UI has sent and report it to the host.
    fn drain_ui(&mut self, output: &mut OutputEvents) {
        let engine = &mut self.engine;
        if let Some(link) = self.link.as_mut() {
            link.ui_to_host(P::UI.specs, output, |event| match event {
                EngineEvent::ParamValue { index, value } => engine.set_param(index, value),
                EngineEvent::Shown { group, page } => engine.shown(group, page),
                EngineEvent::PatchLoad => engine.patch_load(),
                EngineEvent::Action { id, value } => engine.action(id, value),
                EngineEvent::GestureBegin { .. } | EngineEvent::GestureEnd { .. } => {}
            });
        }
    }

    /// Apply a host input event: param values go to the engine and are
    /// published back for the model (design/engine-bridge.md); notes go to the engine
    /// only.
    fn host_event(&mut self, event: &UnknownEvent) {
        if P::NOTE_INPUT
            && let Some(note) = notes::note_event(event)
        {
            self.engine.note(note);
            return;
        }
        if let Some((index, value)) = params::param_value(event, &self.shared.ids, P::UI.specs) {
            self.engine.set_param(index, value);
            if let Some(link) = self.link.as_mut() {
                link.end.publish_host(index, value);
            }
        }
    }

    pub(crate) fn flush(&mut self, input: &InputEvents, output: &mut OutputEvents) {
        self.drain_ui(output);
        for event in input {
            self.host_event(event);
        }
    }
}

/// After the main pair's `n` channels in `slots`: the main pair made up to
/// two, then each of `ports` extra ports' two channels from `pairs`,
/// zeroed, `len` samples each. A channel the host leaves out is one of
/// `spare` (design/hosts.md). The count of channels gathered.
fn extra_channels<'s>(
    slots: &mut [&'s mut [f32]],
    mut n: usize,
    ports: usize,
    pairs: &mut clack_plugin::process::audio::PortPairsIter<'s>,
    spare: std::slice::ChunksExactMut<'s, f32>,
    len: usize,
) -> usize {
    let mut spare = spare.map(|c| {
        let c = &mut c[..len];
        c.fill(0.0);
        c
    });
    for slot in &mut slots[n..2] {
        *slot = spare.next().unwrap_or(&mut []);
    }
    n = 2;
    for _ in 0..ports {
        let mut got = 0;
        if let Some(mut port) = pairs.next()
            && let Ok(channels) = port.channels()
            && let Some(channels) = channels.into_f32()
        {
            for channel in channels {
                if got == 2 {
                    break;
                }
                let o = match channel {
                    ChannelPair::OutputOnly(o)
                    | ChannelPair::InPlace(o)
                    | ChannelPair::InputOutput(_, o) => o,
                    ChannelPair::InputOnly(_) => continue,
                };
                o.fill(0.0);
                slots[n + got] = o;
                got += 1;
            }
        }
        for slot in &mut slots[n + got..n + 2] {
            *slot = spare.next().unwrap_or(&mut []);
        }
        n += 2;
    }
    n
}

/// A batch's sample range, clamped to the block.
fn batch_range((start, end): (Bound<usize>, Bound<usize>), frames: usize) -> (usize, usize) {
    let s = match start {
        Bound::Included(n) => n,
        Bound::Excluded(n) => n + 1,
        Bound::Unbounded => 0,
    };
    let e = match end {
        Bound::Included(n) => n + 1,
        Bound::Excluded(n) => n,
        Bound::Unbounded => frames,
    };
    (s.min(frames), e.min(frames))
}

impl<'a, P: SilkscreenPlugin> PluginAudioProcessor<'a, Shared<P>, MainThread<'a, P>>
    for Processor<'a, P>
{
    fn activate(
        _host: HostAudioProcessorHandle<'a>,
        main_thread: &mut MainThread<'a, P>,
        shared: &'a Shared<P>,
        config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        const {
            assert!(
                P::OUTPUT_PORTS.len() <= MAX_OUTPUT_PORTS,
                "too many OUTPUT_PORTS: at most MAX_OUTPUT_PORTS"
            );
        }
        let link = main_thread
            .link
            .take()
            .ok_or(PluginError::Message("activated twice"))?;
        let mut engine = Gated::new(
            P::engine(config.sample_rate as f32, config.max_frames_count),
            shared.unlocked,
            config.sample_rate as f32,
        );
        // Seed the engine with every current value before the first block,
        // including a state load not yet taken (a project opening).
        // Start *at* those values: smoothers snap rather than glide from
        // whatever the constructor chose.
        link.end.seed_engine(&mut engine);
        link.replay_shown(|group, page| engine.shown(group, page));
        // Allocated here, so `process` needn't (design/hosts.md).
        let max_frames = config.max_frames_count as usize;
        let scratch = if P::OUTPUT_PORTS.is_empty() {
            Vec::new()
        } else {
            vec![0.0; MAX_CHANNELS.min(2 + 2 * P::OUTPUT_PORTS.len()) * max_frames]
        };
        Ok(Self {
            engine,
            link: Some(link),
            shared,
            scratch,
            max_frames,
        })
    }

    fn deactivate(mut self, main_thread: &mut MainThread<'a, P>) {
        main_thread.link = self.link.take();
    }

    fn process(
        &mut self,
        process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError> {
        // Subnormals flush to zero for the whole call, engine included
        // (design/engine-bridge.md); the host's mode comes back on return.
        let _fp = DenormalGuard::new();
        self.engine.begin_block();
        self.drain_ui(events.output);
        let transport = transport::from_clap(process.transport);
        self.engine.transport(&transport);
        if P::DIAGNOSTICS {
            self.shared
                .tempo
                .store(transport.tempo.to_bits(), Ordering::Relaxed);
            self.shared
                .playing
                .store(transport.playing, Ordering::Relaxed);
        }

        let block = audio.frames_count() as usize;
        let mut pairs = audio.port_pairs();
        let Some(mut pair) = pairs.next() else {
            for event in events.input {
                self.host_event(event);
            }
            return Ok(ProcessStatus::Continue);
        };
        let mut channels = pair
            .channels()?
            .into_f32()
            .ok_or(PluginError::Message("expected f32 audio"))?;

        // Gather up to two output channels, pre-filled with the input (or
        // silence), without allocating.
        let mut slots: [&mut [f32]; MAX_CHANNELS] = std::array::from_fn(|_| &mut [][..]);
        let mut n = 0;
        for channel in channels.iter_mut() {
            if n == 2 {
                break;
            }
            let out: &mut [f32] = match channel {
                ChannelPair::InputOnly(_) => continue,
                ChannelPair::OutputOnly(o) => {
                    o.fill(0.0);
                    o
                }
                ChannelPair::InPlace(b) => b,
                ChannelPair::InputOutput(i, o) => {
                    o.copy_from_slice(i);
                    o
                }
            };
            slots[n] = out;
            n += 1;
        }
        // The main pair's channels are what the editor's scope and meters
        // see.
        let main = n;
        // The extra ports' channels after the main pair's, two each, zeroed;
        // one the host leaves out is a scratch channel (design/hosts.md).
        let mut scratch = std::mem::take(&mut self.scratch);
        if !P::OUTPUT_PORTS.is_empty() {
            let len = block.min(self.max_frames);
            n = extra_channels(
                &mut slots,
                n,
                P::OUTPUT_PORTS.len(),
                &mut pairs,
                scratch.chunks_exact_mut(self.max_frames.max(1)),
                len,
            );
        }
        let frames = slots[..n].iter().map(|c| c.len()).min().unwrap_or(0);

        // Sample-accurate: run the engine up to each event time, then apply
        // the events there.
        for batch in events.input.batch() {
            for event in batch.events() {
                self.host_event(event);
            }
            let (start, end) = batch_range(batch.sample_bounds(), frames);
            if start < end {
                let mut sub: [&mut [f32]; MAX_CHANNELS] = std::array::from_fn(|_| &mut [][..]);
                for (dst, src) in sub.iter_mut().zip(slots[..n].iter_mut()) {
                    *dst = &mut src[start..end];
                }
                self.engine.process(&mut sub[..n]);
            }
        }
        // The block's output, for the editor's scope and meters (design/engine-bridge.md).
        if let Some(link) = self.link.as_mut() {
            link.end
                .telemetry()
                .write_block(&mut self.engine, &slots[..main]);
        }
        self.scratch = scratch;

        Ok(if P::AUDIO_INPUT {
            ProcessStatus::ContinueIfNotQuiet
        } else {
            ProcessStatus::Continue
        })
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn start_processing(&mut self) -> Result<(), PluginError> {
        self.shared.processing.store(true, Ordering::Release);
        Ok(())
    }

    fn stop_processing(&mut self) {
        self.shared.processing.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_ranges_clamp_to_the_block() {
        use Bound::*;
        assert_eq!(batch_range((Included(0), Excluded(10)), 64), (0, 10));
        assert_eq!(batch_range((Included(10), Unbounded), 64), (10, 64));
        assert_eq!(batch_range((Unbounded, Included(9)), 64), (0, 10));
        assert_eq!(batch_range((Included(60), Excluded(100)), 64), (60, 64));
    }
}
