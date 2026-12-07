//! Note learn (design/model.md): a button arms a learn of a note param;
//! the next note-on the engine reports sets it, as one undo step.

use silkscreen::bridge::{EngineEvent, LastNote};
use silkscreen::core::EmbeddedRaster;
use silkscreen::model::ParamSpec;
use silkscreen::{Binding, Editor, EditorState, EngineLink, LearnButton, ParamIndex, ParamKnob};
use silkscreen_harness::Harness;
use widgets::faceplate::{self, ids};

/// The widgets' params with Fine a note number, as a drum's note.
static PARAMS: [ParamSpec; 9] = [
    ParamSpec::new("Level", 0.0, 1.0, 0.8).id(1),
    ParamSpec::new("Cutoff", 0.0, 1.0, 0.5).id(2),
    ParamSpec::stepped("Wave", &["Saw", "Square", "Pulse", "Tri", "Sine"], 0).id(3),
    ParamSpec::toggle("Stop", false).id(4),
    ParamSpec::toggle("Sync", false).id(5),
    ParamSpec::stepped("Tuning", &["Free", "Just", "Equal"], 2).id(6),
    ParamSpec::stepped("Select", &["1", "2", "3", "4", "5", "6"], 0).id(7),
    ParamSpec::new("Note", 0.0, 127.0, 36.0).patch_state().id(8),
    ParamSpec::stepped("Mode", &["Mono", "Poly"], 0).id(9),
];

const NOTE: ParamIndex = ParamIndex(7);
/// The engine value slot the engine reports its last note-on in.
const SLOT: usize = 3;

fn editor(link: Box<dyn EngineLink>) -> Editor {
    let mut controls = widgets::controls();
    controls.fine = Box::new(ParamKnob::new(NOTE));
    controls.sync = Box::new(LearnButton::new(NOTE, SLOT));
    let state = EditorState::new(&faceplate::LAYOUT, &PARAMS, controls.into_array(), link);
    Editor::new(state, Box::new(EmbeddedRaster::new(&faceplate::FACEPLATE)))
}

/// The harness with one note-on reported before anything is armed, as an
/// engine that has played already.
fn harness() -> (Harness, LastNote) {
    let mut h = Harness::new(editor, 1.0);
    let mut last = LastNote::new();
    last.on(60);
    h.engine_value(SLOT, last.value()).advance(16.0);
    (h, last)
}

fn waiting(h: &Harness) -> bool {
    h.model().learning().is_some()
}

#[test]
fn the_next_note_sets_the_param_as_one_undo_step() {
    let (mut h, mut last) = harness();
    h.click(ids::SYNC).advance(16.0);
    assert!(waiting(&h));
    assert_eq!(
        h.model().get(NOTE),
        36.0,
        "the note before arming isn't learnt"
    );
    let _ = h.engine_events();

    last.on(42);
    h.engine_value(SLOT, last.value()).advance(16.0);
    assert_eq!(h.model().get(NOTE), 42.0);
    assert!(!waiting(&h), "one note, then the learn ends");
    // The engine hears it as a gesture, so the host records it.
    let events = h.engine_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::GestureBegin { index } if *index == NOTE)),
        "{events:?}"
    );

    // Later notes leave it alone.
    last.on(50);
    h.engine_value(SLOT, last.value()).advance(16.0);
    assert_eq!(h.model().get(NOTE), 42.0);

    assert!(h.editor_mut().undo());
    assert_eq!(h.model().get(NOTE), 36.0);
    assert!(h.editor_mut().redo());
    assert_eq!(h.model().get(NOTE), 42.0);
}

#[test]
fn the_same_key_again_is_a_note() {
    let (mut h, mut last) = harness();
    h.click(ids::SYNC).advance(16.0);
    last.on(60);
    h.engine_value(SLOT, last.value()).advance(16.0);
    assert_eq!(h.model().get(NOTE), 60.0);
    assert!(!waiting(&h));
}

#[test]
fn a_second_click_cancels() {
    let (mut h, mut last) = harness();
    h.click(ids::SYNC).advance(16.0);
    h.advance(1000.0).click(ids::SYNC).advance(16.0);
    assert!(!waiting(&h));
    last.on(42);
    h.engine_value(SLOT, last.value()).advance(16.0);
    assert_eq!(h.model().get(NOTE), 36.0);
    assert!(
        !h.model().can_undo(),
        "arming and cancelling record nothing"
    );
}

#[test]
fn the_lamp_lights_while_waiting() {
    let (mut h, mut last) = harness();
    let button = LearnButton::new(NOTE, SLOT);
    let lamp = |h: &Harness| button.display(h.model()).value;
    assert_eq!(lamp(&h), 0.0);
    h.snapshot();
    h.click(ids::SYNC).advance(16.0);
    assert_eq!(lamp(&h), 1.0);
    h.snapshot();
    let r = faceplate::LAYOUT.control(ids::SYNC).rect.to_physical(1.0);
    assert!(h.last_damage().iter().any(|d| d.intersects(&r)), "lit");
    // A note equal to the param's value changes nothing but the lamp.
    last.on(36);
    h.engine_value(SLOT, last.value()).advance(16.0);
    h.snapshot();
    assert_eq!(lamp(&h), 0.0);
    assert!(h.last_damage().iter().any(|d| d.intersects(&r)), "unlit");
}

#[test]
fn the_tooltip_says_what_a_click_does() {
    let (mut h, _) = harness();
    let tip = |h: &Harness| h.editor().state.describe(ids::SYNC).unwrap();
    assert_eq!(tip(&h), "Learn Note (36) from the next note played");
    h.click(ids::SYNC).advance(16.0);
    assert_eq!(tip(&h), "Play a note for Note; click to cancel");
}

#[test]
#[should_panic(expected = "Give LearnButton a slot under 16")]
fn a_slot_past_the_engine_values_fails_naming_the_fix() {
    let mut controls = widgets::controls();
    controls.fine = Box::new(ParamKnob::new(NOTE));
    controls.sync = Box::new(LearnButton::new(NOTE, 16));
    let _ = EditorState::new(
        &faceplate::LAYOUT,
        &PARAMS,
        controls.into_array(),
        Box::new(silkscreen::bridge::NullLink),
    );
}
