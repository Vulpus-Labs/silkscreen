use crate::Engine;

/// Dense index of a parameter in the editor's `ParamSpec` table. Mapping to
/// stable host ids (e.g. CLAP param ids) happens at the host boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParamIndex(pub u32);

impl ParamIndex {
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// What the model tells the engine, in order.
///
/// Values are plain (not normalized) `f32`. Gesture brackets let the engine
/// forward begin/end to the host for automation recording.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EngineEvent {
    ParamValue {
        index: ParamIndex,
        value: f32,
    },
    GestureBegin {
        index: ParamIndex,
    },
    GestureEnd {
        index: ParamIndex,
    },
    /// The editor shows `page` of page group `group` ([design/engine-bridge.md]): view
    /// state, not a param, so never saved, automated or undone. An engine
    /// whose telemetry follows the page (a scope per layer) reads it in
    /// `Engine::shown`. Sent when an editor is made and on every change. A
    /// resync after an overflow doesn't repeat it: the engine keeps the
    /// last page it heard of until the next change.
    ///
    /// [design/engine-bridge.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/engine-bridge.md
    Shown {
        group: u16,
        page: u16,
    },
    /// A whole patch replaces the current one ([design/engine-bridge.md]): the values
    /// that follow, a preset's, belong to it. Sent ahead of a preset load's
    /// gestures, and handed to the engine ahead of a state load's values.
    /// Engines that fade the swap read it in `Engine::patch_load`;
    /// the host never hears of it. Lost, with the rest of the queue, in an
    /// overflow resync, when the values arrive unmarked.
    ///
    /// [design/engine-bridge.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/engine-bridge.md
    PatchLoad,
    /// A momentary command from the editor ([design/engine-bridge.md]):
    /// `id` and `value` mean what the engine says they mean, as an
    /// audition pad's voice and velocity. Not a param, so never saved,
    /// automated or undone, and the host never hears of it. Engines read
    /// it in `Engine::action`. Lost, with the rest of the queue, in an
    /// overflow resync.
    ///
    /// [design/engine-bridge.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/engine-bridge.md
    Action {
        id: u16,
        value: f32,
    },
}

impl EngineEvent {
    /// The param the event is about; none for [`EngineEvent::Shown`],
    /// [`EngineEvent::PatchLoad`] and [`EngineEvent::Action`].
    pub fn index(&self) -> Option<ParamIndex> {
        match *self {
            EngineEvent::ParamValue { index, .. }
            | EngineEvent::GestureBegin { index }
            | EngineEvent::GestureEnd { index } => Some(index),
            EngineEvent::Shown { .. } | EngineEvent::PatchLoad | EngineEvent::Action { .. } => None,
        }
    }

    /// Hand the event to `engine`: the one place that says which
    /// [`Engine`] hook each event calls. `ParamValue` calls `set_param`,
    /// `Shown` `shown`, `PatchLoad` `patch_load` and `Action` `action`.
    /// Gesture brackets call nothing: they are for the host's automation,
    /// not the engine. Hosts call this for each event they drain; it
    /// allocates nothing and takes no lock, so it is safe on the audio
    /// thread. The match names every variant, so a new event fails to
    /// compile until it is handled here.
    pub fn deliver<E: Engine + ?Sized>(self, engine: &mut E) {
        match self {
            EngineEvent::ParamValue { index, value } => engine.set_param(index, value),
            EngineEvent::Shown { group, page } => engine.shown(group, page),
            EngineEvent::PatchLoad => engine.patch_load(),
            EngineEvent::Action { id, value } => engine.action(id, value),
            EngineEvent::GestureBegin { .. } | EngineEvent::GestureEnd { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records each hook call as text.
    #[derive(Default)]
    struct Calls(Vec<String>);

    impl Engine for Calls {
        fn set_param(&mut self, index: ParamIndex, value: f32) {
            self.0.push(format!("set_param {} {value}", index.0));
        }
        fn process(&mut self, _channels: &mut [&mut [f32]]) {}
        fn shown(&mut self, group: u16, page: u16) {
            self.0.push(format!("shown {group} {page}"));
        }
        fn patch_load(&mut self) {
            self.0.push("patch_load".into());
        }
        fn action(&mut self, id: u16, value: f32) {
            self.0.push(format!("action {id} {value}"));
        }
    }

    #[test]
    fn each_event_reaches_its_hook_with_its_values() {
        let mut engine = Calls::default();
        EngineEvent::ParamValue {
            index: ParamIndex(3),
            value: 0.25,
        }
        .deliver(&mut engine);
        EngineEvent::Shown { group: 1, page: 2 }.deliver(&mut engine);
        EngineEvent::PatchLoad.deliver(&mut engine);
        EngineEvent::Action { id: 7, value: 0.5 }.deliver(&mut engine);
        assert_eq!(
            engine.0,
            [
                "set_param 3 0.25",
                "shown 1 2",
                "patch_load",
                "action 7 0.5"
            ]
        );
    }

    #[test]
    fn gestures_call_no_hook() {
        let mut engine = Calls::default();
        EngineEvent::GestureBegin {
            index: ParamIndex(1),
        }
        .deliver(&mut engine);
        EngineEvent::GestureEnd {
            index: ParamIndex(1),
        }
        .deliver(&mut engine);
        assert!(engine.0.is_empty());
    }
}
