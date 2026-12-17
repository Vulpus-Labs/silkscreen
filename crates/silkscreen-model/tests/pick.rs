//! `ParamPick` and `ActionButton` (design/model.md).

use silkscreen_core::{
    ControlEvent, ControlId, ControlKind, ControlSpec, Layout, Modifiers, MouseButton, Point, Rect,
    Size, WidgetState,
};
use silkscreen_model::{
    ActionButton, Binding, Controller, Model, ModelEvent, ParamIndex, ParamPick, ParamSpec,
    UiRequest,
};

static SPECS: [ParamSpec; 4] = [
    ParamSpec::stepped("Mode", &["Mono", "Stereo", "Wide"], 0),
    ParamSpec::toggle("Dry Cut", false),
    ParamSpec::new("Mix", 0.0, 1.0, 0.5),
    ParamSpec::stepped(
        "Grid",
        &["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"],
        0,
    ),
];
const MODE: ParamIndex = ParamIndex(0);
const CUT: ParamIndex = ParamIndex(1);
const MIX: ParamIndex = ParamIndex(2);
const GRID: ParamIndex = ParamIndex(3);

static CONTROLS: [ControlSpec; 3] = [
    ControlSpec::new(
        ControlId(0),
        "button.a",
        ControlKind::Button,
        Rect::new(0.0, 0.0, 10.0, 10.0),
    ),
    ControlSpec::new(
        ControlId(1),
        "knob.k",
        ControlKind::Knob,
        Rect::new(0.0, 0.0, 10.0, 10.0),
    ),
    ControlSpec::new(
        ControlId(2),
        "action.a",
        ControlKind::Action,
        Rect::new(0.0, 0.0, 10.0, 10.0),
    ),
];
const LAYOUT: Layout = Layout::new(Size::new(100.0, 100.0), &CONTROLS);
const BUTTON: ControlId = ControlId(0);

fn attach(b: &mut dyn Binding, control: usize) -> Result<(), String> {
    b.attach(&CONTROLS[control], &SPECS, &LAYOUT)
}

fn rig(b: impl Binding + 'static) -> (Model, Controller) {
    let mut b: Box<dyn Binding> = Box::new(b);
    attach(&mut *b, 0).unwrap();
    (Model::new(&SPECS), Controller::new([b]))
}

fn click(model: &mut Model, c: &mut Controller) {
    let event = ControlEvent::Click {
        count: 1,
        mods: Modifiers::NONE,
    };
    c.handle_control(model, BUTTON, &event);
}

fn press(model: &mut Model, c: &mut Controller, button: MouseButton, mods: Modifiers) {
    let event = ControlEvent::Press {
        pos: Point::new(1.0, 1.0),
        button,
        mods,
    };
    c.handle_control(model, BUTTON, &event);
}

fn gestures(model: &Model, since: &mut silkscreen_model::Cursor) -> usize {
    model
        .log()
        .read(since)
        .filter(|e| matches!(e, ModelEvent::GestureBegin { .. }))
        .count()
}

#[test]
fn a_click_picks_its_position_and_lights_the_key() {
    let (mut model, mut c) = rig(ParamPick::new(MODE, 1));
    let lit = |m: &Model, c: &Controller| c.binding(BUTTON).display(m);
    assert_eq!(lit(&model, &c), WidgetState::stepped(0.0, 2));
    click(&mut model, &mut c);
    assert_eq!(model.get(MODE), 1.0);
    assert_eq!(lit(&model, &c), WidgetState::stepped(1.0, 2));
    assert_eq!(c.binding(BUTTON).params(), &[MODE]);
}

#[test]
fn clicking_while_lit_does_nothing_without_a_return() {
    let (mut model, mut c) = rig(ParamPick::new(MODE, 1));
    click(&mut model, &mut c);
    let mut since = model.log().cursor();
    click(&mut model, &mut c);
    assert_eq!(model.get(MODE), 1.0);
    assert_eq!(gestures(&model, &mut since), 0, "no empty gesture");
}

#[test]
fn clicking_while_lit_returns_when_asked() {
    let (mut model, mut c) = rig(ParamPick::new(GRID, 7).return_to(0));
    click(&mut model, &mut c);
    assert_eq!(model.get(GRID), 7.0);
    click(&mut model, &mut c);
    assert_eq!(model.get(GRID), 0.0);
    click(&mut model, &mut c);
    assert_eq!(model.get(GRID), 7.0);
}

#[test]
fn each_pick_is_one_gesture_and_one_undo_step() {
    let (mut model, mut c) = rig(ParamPick::new(MODE, 2).return_to(1));
    let mut since = model.log().cursor();
    click(&mut model, &mut c);
    assert_eq!(gestures(&model, &mut since), 1);
    click(&mut model, &mut c); // returns to 1
    assert_eq!(gestures(&model, &mut since), 1);
    assert_eq!(model.get(MODE), 1.0);
    assert!(model.undo());
    assert_eq!(model.get(MODE), 2.0);
    assert!(model.undo());
    assert_eq!(model.get(MODE), 0.0);
    assert!(!model.can_undo());
}

#[test]
fn pick_attach_errors_say_what_to_change() {
    let err = |mut b: ParamPick, control| attach(&mut b, control).unwrap_err();
    assert_eq!(
        err(ParamPick::new(CUT, 0), 0),
        "uses ParamPick on param \"Dry Cut\", which is not stepped. Make it \
         ParamSpec::stepped(..) with a label for each position the keys pick; \
         for an on/off param use ParamToggle"
    );
    assert!(err(ParamPick::new(MIX, 0), 0).contains("which is not stepped"));
    assert_eq!(
        err(ParamPick::new(MODE, 3), 0),
        "picks position 3 of param \"Mode\", which has 3 positions (\"Mono\", \"Stereo\", \
         \"Wide\"), numbered from 0. Pick a position below 3"
    );
    assert_eq!(
        err(ParamPick::new(MODE, 1).return_to(5), 0),
        "picks return position 5 of param \"Mode\", which has 3 positions (\"Mono\", \
         \"Stereo\", \"Wide\"), numbered from 0. Pick a position below 3"
    );
    assert_eq!(
        err(ParamPick::new(GRID, 10), 0),
        "picks position 10 of param \"Grid\", which has 10 positions, numbered from 0. \
         Pick a position below 10"
    );
    assert_eq!(
        err(ParamPick::new(MODE, 0), 1),
        "is a knob but is bound with ParamPick, which drives buttons and toggles. \
         Use the knob's own binding"
    );
    assert!(err(ParamPick::new(ParamIndex(9), 0), 0).contains("param table has only 4"));
}

#[test]
fn an_action_sends_on_press_and_with_shift_another_value() {
    let (mut model, mut c) = rig(ActionButton::new(7, 0.5).shift_value(1.0));
    press(&mut model, &mut c, MouseButton::Left, Modifiers::NONE);
    press(&mut model, &mut c, MouseButton::Left, Modifiers::SHIFT);
    press(&mut model, &mut c, MouseButton::Right, Modifiers::NONE);
    let sent: Vec<(u16, f32)> = model
        .take_requests()
        .into_iter()
        .map(|r| match r {
            UiRequest::Action { id, value } => (id, value),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(sent, [(7, 0.5), (7, 1.0), (7, 0.5)]);
}

#[test]
fn shift_sends_the_same_value_without_a_shift_value() {
    let (mut model, mut c) = rig(ActionButton::new(3, 0.8));
    press(&mut model, &mut c, MouseButton::Left, Modifiers::SHIFT);
    assert_eq!(
        model.take_requests(),
        [UiRequest::Action { id: 3, value: 0.8 }]
    );
}

#[test]
fn an_action_changes_no_param_and_is_not_undoable() {
    let (mut model, mut c) = rig(ActionButton::new(7, 1.0));
    press(&mut model, &mut c, MouseButton::Left, Modifiers::NONE);
    click(&mut model, &mut c);
    assert!(!model.can_undo());
    assert!(c.binding(BUTTON).params().is_empty());
    assert_eq!(c.binding(BUTTON).display(&model), WidgetState::default());
}

#[test]
fn an_action_describes_itself_with_its_text() {
    let (model, c) = rig(ActionButton::new(7, 1.0));
    assert_eq!(c.binding(BUTTON).describe(&model), None);
    let (model, c) = rig(ActionButton::new(7, 1.0).tooltip("Play KICK; Shift-click accented"));
    assert_eq!(
        c.binding(BUTTON).describe(&model).as_deref(),
        Some("Play KICK; Shift-click accented")
    );
}

#[test]
fn action_attach_takes_keys_only() {
    assert!(attach(&mut ActionButton::new(1, 1.0), 0).is_ok());
    assert!(attach(&mut ActionButton::new(1, 1.0), 2).is_ok());
    assert_eq!(
        attach(&mut ActionButton::new(1, 1.0), 1).unwrap_err(),
        "is a knob but is bound with ActionButton, which drives keys (action.<name>, \
         button.<name>). Use the knob's own binding"
    );
}
