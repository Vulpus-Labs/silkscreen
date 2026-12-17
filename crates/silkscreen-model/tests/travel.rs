//! `Travel`: two custom bindings built on it (a knob that snaps to steps
//! in a mode another param sets, and a fader that moves a second param),
//! and the edge cases of the knob's and fader's handling.
#![allow(clippy::needless_pass_by_value)]

use silkscreen_core::{
    ControlEvent, ControlId, ControlKind, ControlSpec, Layout, Modifiers, MouseButton, Point, Rect,
    Size, Vec2, WidgetState,
};
use silkscreen_model::{
    Binding, Controller, Edit, HostEvent, Model, ModelEvent, Move, Origin, ParamFader, ParamIndex,
    ParamKnob, ParamSpec, Travel,
};

const PITCH: ParamIndex = ParamIndex(0);
const SNAP: ParamIndex = ParamIndex(1);
const START: ParamIndex = ParamIndex(2);
const END: ParamIndex = ParamIndex(3);

static SPECS: [ParamSpec; 4] = [
    ParamSpec::new("Pitch", -24.0, 24.0, 0.0),
    ParamSpec::toggle("Snap", false),
    ParamSpec::new("Start", 0.0, 1.0, 0.2),
    ParamSpec::new("End", 0.0, 1.0, 0.5),
];

const KNOB: ControlId = ControlId(0);
const FADER: ControlId = ControlId(1);
static CONTROLS: [ControlSpec; 2] = [
    ControlSpec::new(
        KNOB,
        "pitch",
        ControlKind::Knob,
        Rect::new(0.0, 0.0, 40.0, 40.0),
    ),
    // 20 wide: a 12-high cap, so 88 px of travel.
    ControlSpec::new(
        FADER,
        "start",
        ControlKind::Fader,
        Rect::new(0.0, 0.0, 20.0, 100.0),
    ),
];
static LAYOUT: Layout = Layout::new(Size::new(40.0, 100.0), &CONTROLS);
const TRAVEL: f32 = 88.0;

/// A pitch knob that, while Snap is on, lands on whole semitones and
/// whose wheel moves one semitone a line. A drag keeps the mode it began
/// in.
#[derive(Debug)]
struct SnapKnob {
    params: [ParamIndex; 2],
    travel: Travel,
    snapped: bool,
}

impl SnapKnob {
    fn new() -> Self {
        Self {
            params: [PITCH, SNAP],
            travel: Travel::knob(),
            snapped: false,
        }
    }

    /// The pitch at `position`: whole semitones while snapped.
    fn pitch(&self, edit: &Edit<'_>, position: f32) -> f32 {
        let pitch = edit.model().spec(PITCH).denormalize(position);
        if self.snapped { pitch.round() } else { pitch }
    }
}

impl Binding for SnapKnob {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if !self.travel.dragging() {
            self.snapped = edit.get(SNAP) >= 0.5;
            // 49 semitones from -24 to 24: the wheel steps one.
            self.travel.steps = if self.snapped { 49 } else { 0 };
        }
        match self.travel.on_event(event, edit.get_normalized(PITCH)) {
            Some(Move::Begin) => edit.begin(PITCH),
            // Unanswered: a slow drag accumulates to the next semitone.
            Some(Move::Set(position)) => edit.set(PITCH, self.pitch(edit, position)),
            Some(Move::End) => edit.end(PITCH),
            Some(Move::Commit(position)) => edit.commit(PITCH, self.pitch(edit, position)),
            Some(Move::Reset) => edit.reset(PITCH),
            None => {}
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::value(model.get_normalized(PITCH))
    }

    fn params(&self) -> &[ParamIndex] {
        &self.params
    }
}

/// The Start fader of a window: End follows at the distance it had when
/// the move began, and the pair stops where End would leave its range.
/// End's gesture opens when End first moves, and a drag is one undo step.
#[derive(Debug)]
struct WindowFader {
    params: [ParamIndex; 1],
    travel: Travel,
    /// End less Start, as the move began.
    gap: f32,
    end_open: bool,
}

impl WindowFader {
    fn new() -> Self {
        Self {
            params: [START],
            travel: Travel::fader(),
            gap: 0.0,
            end_open: false,
        }
    }

    /// Start as near `start` as End's range allows, and End.
    fn pair(&self, start: f32) -> (f32, f32) {
        let start = start.clamp(-self.gap, 1.0 - self.gap);
        (start, start + self.gap)
    }

    /// One complete move of the pair: one undo step.
    fn commit(&self, edit: &mut Edit<'_>, start: f32) {
        let (start, end) = self.pair(start);
        edit.group(|edit| {
            edit.commit(START, start);
            edit.commit(END, end);
        });
    }
}

impl Binding for WindowFader {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if !self.travel.dragging() {
            self.gap = edit.get(END) - edit.get(START);
        }
        let spec = edit.model().spec(START);
        match self.travel.on_event(event, edit.get_normalized(START)) {
            Some(Move::Begin) => {
                edit.begin(START);
                self.end_open = false;
            }
            Some(Move::Set(position)) => {
                let asked = spec.denormalize(position);
                let (start, end) = self.pair(asked);
                edit.set(START, start);
                if end != edit.get(END) && !self.end_open {
                    edit.begin(END);
                    self.end_open = true;
                }
                edit.set(END, end);
                if start != asked {
                    // Stopped at End's limit: turning back responds at once.
                    self.travel.hold(spec.normalize(start));
                }
            }
            Some(Move::End) => {
                let end_open = self.end_open;
                edit.group(|edit| {
                    edit.end(START);
                    if end_open {
                        edit.end(END);
                    }
                });
            }
            Some(Move::Commit(position)) => self.commit(edit, spec.denormalize(position)),
            Some(Move::Reset) => self.commit(edit, spec.default),
            None => {}
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::value(model.get_normalized(START))
    }

    fn params(&self) -> &[ParamIndex] {
        &self.params
    }

    fn attach(&mut self, control: &ControlSpec, _: &[ParamSpec], _: &Layout) -> Result<(), String> {
        self.travel.attach(control);
        Ok(())
    }
}

struct Rig {
    model: Model,
    controller: Controller,
    cursor: silkscreen_model::Cursor,
}

impl Rig {
    fn new(knob: Box<dyn Binding>, mut fader: Box<dyn Binding>) -> Self {
        fader
            .attach(&CONTROLS[1], &SPECS, &LAYOUT)
            .expect("attaches");
        let model = Model::new(&SPECS);
        let cursor = model.log().cursor();
        Self {
            model,
            controller: Controller::new(vec![knob, fader]),
            cursor,
        }
    }

    fn custom() -> Self {
        Self::new(Box::new(SnapKnob::new()), Box::new(WindowFader::new()))
    }

    fn stock() -> Self {
        Self::new(
            Box::new(ParamKnob::new(PITCH)),
            Box::new(ParamFader::new(START)),
        )
    }

    fn send(&mut self, control: ControlId, event: ControlEvent) -> &mut Self {
        self.controller
            .handle_control(&mut self.model, control, &event);
        self
    }

    fn start(&mut self, control: ControlId) -> &mut Self {
        let (pos, mods) = (Point::new(10.0, 50.0), Modifiers::NONE);
        self.send(control, ControlEvent::DragStart { pos, mods })
    }

    fn by(&mut self, control: ControlId, dy: f32) -> &mut Self {
        self.send(
            control,
            ControlEvent::Drag {
                delta: Vec2::new(0.0, dy),
                pos: Point::new(10.0, 50.0),
                mods: Modifiers::NONE,
            },
        )
    }

    fn finish(&mut self, control: ControlId) -> &mut Self {
        let mods = Modifiers::NONE;
        self.send(control, ControlEvent::DragEnd { over: None, mods })
    }

    fn wheel(&mut self, control: ControlId, lines: f32) -> &mut Self {
        self.send(
            control,
            ControlEvent::Wheel {
                delta: Vec2::new(0.0, lines),
                mods: Modifiers::NONE,
            },
        )
    }

    fn click(&mut self, control: ControlId, count: u8) -> &mut Self {
        let mods = Modifiers::NONE;
        self.send(control, ControlEvent::Click { count, mods })
    }

    fn press(&mut self, control: ControlId, y: f32) -> &mut Self {
        self.send(
            control,
            ControlEvent::Press {
                pos: Point::new(10.0, y),
                button: MouseButton::Left,
                mods: Modifiers::NONE,
            },
        )
    }

    fn get(&self, p: ParamIndex) -> f32 {
        self.model.get(p)
    }

    fn events(&mut self) -> Vec<ModelEvent> {
        self.model.log().read(&mut self.cursor).copied().collect()
    }

    /// The log as "B", "E" and "C" (begin, end, changed) with each
    /// param's index: "B2 C2 B3 C3".
    fn shape(&mut self) -> String {
        let words: Vec<String> = self
            .events()
            .iter()
            .map(|e| match e {
                ModelEvent::GestureBegin { param, .. } => format!("B{}", param.0),
                ModelEvent::GestureEnd { param, .. } => format!("E{}", param.0),
                ModelEvent::ParamChanged { param, .. } => format!("C{}", param.0),
            })
            .collect();
        words.join(" ")
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

// ---- a knob that snaps in a mode set by another param ----------------------

#[test]
fn unsnapped_the_knob_is_an_ordinary_knob() {
    let mut r = Rig::custom();
    // 10 of 200 px: 0.05 of 48 semitones.
    r.start(KNOB).by(KNOB, -10.0).finish(KNOB);
    assert!(close(r.get(PITCH), 2.4), "{}", r.get(PITCH));
    r.wheel(KNOB, 1.0);
    assert!(close(r.get(PITCH), 2.88), "1% a line: {}", r.get(PITCH));
}

#[test]
fn snapped_a_slow_drag_lands_on_semitones_and_still_gets_there() {
    let mut r = Rig::custom();
    r.model.edit(Origin::Ui).commit(SNAP, 1.0);
    r.start(KNOB);
    // A pixel at a time: 0.24 semitones a move, never a whole one.
    for _ in 0..20 {
        r.by(KNOB, -1.0);
        assert_eq!(r.get(PITCH).fract(), 0.0, "{}", r.get(PITCH));
    }
    r.finish(KNOB);
    assert_eq!(r.get(PITCH), 5.0, "4.8 semitones, to the nearest");
}

#[test]
fn snapped_the_wheel_moves_one_semitone_a_line() {
    let mut r = Rig::custom();
    r.model.edit(Origin::Ui).commit(SNAP, 1.0);
    r.events();
    r.wheel(KNOB, 1.0).wheel(KNOB, 1.0);
    assert_eq!(r.get(PITCH), 2.0);
    r.wheel(KNOB, -1.0);
    assert_eq!(r.get(PITCH), 1.0);
    assert_eq!(
        r.shape(),
        "B0 C0 E0 B0 C0 E0 B0 C0 E0",
        "each line a gesture"
    );
}

#[test]
fn a_drag_keeps_the_mode_it_began_in() {
    let mut r = Rig::custom();
    r.start(KNOB).by(KNOB, -10.0);
    // Automation turns Snap on mid-drag.
    r.model.edit(Origin::Host).set(SNAP, 1.0);
    r.by(KNOB, -10.0).finish(KNOB);
    assert!(
        close(r.get(PITCH), 4.8),
        "still unsnapped: {}",
        r.get(PITCH)
    );
    assert!(!r.model.in_gesture(PITCH));
    assert!(r.model.undo(), "one undo step");
    assert_eq!(r.get(PITCH), 0.0);
    // The next drag is snapped.
    r.start(KNOB).by(KNOB, -10.0).finish(KNOB);
    assert_eq!(r.get(PITCH), 2.0);
}

// ---- a fader that moves a second param -------------------------------------

#[test]
fn the_fader_carries_the_second_param_and_holds_at_its_limit() {
    let mut r = Rig::custom();
    r.events();
    // Start 0.2, End 0.5: Start can go to 0.7 before End reaches 1.
    r.start(FADER).by(FADER, -TRAVEL);
    assert!(close(r.get(START), 0.7), "{}", r.get(START));
    assert!(close(r.get(END), 1.0), "{}", r.get(END));
    // Back a tenth of the travel: both move at once, from the limit.
    r.by(FADER, TRAVEL * 0.1);
    assert!(close(r.get(START), 0.6), "{}", r.get(START));
    assert!(close(r.get(END), 0.9), "{}", r.get(END));
    r.finish(FADER);
    assert_eq!(r.shape(), "B2 C2 B3 C3 C2 C3 E2 E3");
    assert!(r.model.undo(), "the drag is one undo step");
    assert_eq!((r.get(START), r.get(END)), (0.2, 0.5));
    assert!(!r.model.can_undo());
}

#[test]
fn the_second_gesture_opens_only_when_it_moves() {
    let mut r = Rig::custom();
    r.events();
    r.start(FADER).by(FADER, 0.0).finish(FADER);
    assert_eq!(r.shape(), "B2 E2");
}

#[test]
fn a_jump_a_wheel_line_and_a_reset_each_move_the_pair_as_one_step() {
    let mut r = Rig::custom();
    // A click on the track, low down.
    let g = silkscreen_core::FaderGeometry::new(CONTROLS[1].rect);
    r.press(FADER, g.cap(0.1).center().y).click(FADER, 1);
    assert!(close(r.get(START), 0.1), "{}", r.get(START));
    assert!(close(r.get(END), 0.4), "{}", r.get(END));
    r.wheel(FADER, 1.0);
    assert!(close(r.get(START), 0.11), "{}", r.get(START));
    assert!(close(r.get(END), 0.41), "{}", r.get(END));
    // Reset: Start to its default, End still the gap above.
    r.click(FADER, 2);
    assert_eq!(r.get(START), 0.2);
    assert!(close(r.get(END), 0.5), "{}", r.get(END));
    for (start, end) in [(0.11, 0.41), (0.1, 0.4), (0.2, 0.5)] {
        assert!(r.model.undo());
        assert!(close(r.get(START), start) && close(r.get(END), end));
    }
    assert!(!r.model.can_undo());
}

#[test]
fn a_wheel_during_the_drag_leaves_its_gestures_to_the_drag() {
    let mut r = Rig::custom();
    r.start(FADER).by(FADER, -8.8);
    r.wheel(FADER, 1.0);
    assert!(r.model.in_gesture(START), "the drag's gesture stays open");
    r.by(FADER, -8.8).finish(FADER);
    assert!(!r.model.in_gesture(START) && !r.model.in_gesture(END));
}

// ---- the stock knob's and fader's edge cases -------------------------------

#[test]
fn a_wheel_a_reset_or_a_preset_load_during_a_drag_leaves_its_gesture_open() {
    let mut r = Rig::stock();
    r.events();
    r.start(KNOB).by(KNOB, -10.0);
    r.wheel(KNOB, 1.0);
    r.click(KNOB, 2);
    r.controller
        .handle_host(&mut r.model, HostEvent::StateLoaded(vec![(PITCH, 6.0)]));
    assert!(r.model.in_gesture(PITCH));
    r.by(KNOB, -10.0).finish(KNOB);
    assert!(!r.model.in_gesture(PITCH));
    let shape = r.shape();
    assert!(
        shape.starts_with("B0 ") && shape.ends_with(" E0"),
        "{shape}"
    );
    assert_eq!(shape.matches("B0").count(), 1, "{shape}");
    assert_eq!(shape.matches("E0").count(), 1, "{shape}");
}

#[test]
fn a_press_on_the_track_jumps_only_if_it_becomes_a_click() {
    let mut r = Rig::stock();
    let g = silkscreen_core::FaderGeometry::new(CONTROLS[1].rect);
    r.press(FADER, g.cap(0.9).center().y);
    r.start(FADER).by(FADER, -8.8).finish(FADER);
    assert!(
        close(r.get(START), 0.3),
        "dragged, no jump: {}",
        r.get(START)
    );
    // A click after the drag finds nothing to jump to.
    r.click(FADER, 1);
    assert!(close(r.get(START), 0.3), "{}", r.get(START));
    r.press(FADER, g.cap(0.9).center().y).click(FADER, 1);
    assert!(close(r.get(START), 0.9), "clicked: {}", r.get(START));
}

#[test]
fn the_fader_switches_fine_mid_drag_without_a_jump() {
    let mut r = Rig::stock();
    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    r.start(FADER).by(FADER, -8.8);
    r.send(
        FADER,
        ControlEvent::Drag {
            delta: Vec2::new(0.0, -8.8),
            pos: Point::new(10.0, 50.0),
            mods: shift,
        },
    );
    r.by(FADER, -8.8).finish(FADER);
    assert!(close(r.get(START), 0.41), "{}", r.get(START));
}

#[test]
fn a_drag_end_without_a_drag_does_nothing() {
    let mut r = Rig::custom();
    r.events();
    r.finish(KNOB).finish(FADER);
    r.by(FADER, -10.0);
    assert_eq!(r.shape(), "");
}

#[test]
fn knob_and_fader_settings_changed_after_construction_are_honoured() {
    let mut model = Model::new(&SPECS);
    let mut knob = ParamKnob::new(PITCH);
    knob.drag_px = 100.0;
    let mut fader = ParamFader::new(START);
    fader
        .attach(&CONTROLS[1], &SPECS, &LAYOUT)
        .expect("attaches");
    fader.wheel_step = 0.1;
    let (pos, mods) = (Point::new(10.0, 50.0), Modifiers::NONE);
    let drag = |dy| ControlEvent::Drag {
        delta: Vec2::new(0.0, dy),
        pos,
        mods,
    };
    knob.on_event(
        &ControlEvent::DragStart { pos, mods },
        &mut model.edit(Origin::Ui),
    );
    knob.on_event(&drag(-10.0), &mut model.edit(Origin::Ui));
    assert!(close(model.get(PITCH), 4.8), "{}", model.get(PITCH));
    // Changed mid-drag, it applies from the next move.
    knob.drag_px = 50.0;
    knob.on_event(&drag(-10.0), &mut model.edit(Origin::Ui));
    assert!(close(model.get(PITCH), 14.4), "{}", model.get(PITCH));
    knob.on_event(
        &ControlEvent::DragEnd { over: None, mods },
        &mut model.edit(Origin::Ui),
    );
    fader.on_event(
        &ControlEvent::Wheel {
            delta: Vec2::new(0.0, 1.0),
            mods,
        },
        &mut model.edit(Origin::Ui),
    );
    assert!(close(model.get(START), 0.3), "{}", model.get(START));
}
