//! `ParamPick` and `ActionButton` on the widgets faceplate: the latching
//! button and an action key, rebound for the test (their own snapshots are
//! the plugins').

use silkscreen::EngineEvent;
use silkscreen::bridge::EngineLink;
use silkscreen::core::Modifiers;
use silkscreen::{ActionButton, Editor, EditorState, ParamPick};
use silkscreen_harness::Harness;
use widgets::{PARAMS, SELECT, faceplate, faceplate::ids};

fn editor(link: Box<dyn EngineLink>) -> Editor {
    let mut c = widgets::controls();
    c.sync = Box::new(ParamPick::new(SELECT, 4).return_to(0));
    c.init = Box::new(
        ActionButton::new(9, 0.5)
            .shift_value(1.0)
            .tooltip("Play INIT; Shift-click accented"),
    );
    let state = EditorState::new(&faceplate::LAYOUT, &PARAMS, c.into_array(), link);
    Editor::new(
        state,
        Box::new(silkscreen::core::EmbeddedRaster::new(&faceplate::FACEPLATE)),
    )
}

#[test]
fn the_button_picks_a_position_and_clicks_off() {
    let mut h = Harness::new(editor, 1.0);
    h.click(ids::SYNC);
    assert_eq!(h.model().get(SELECT), 4.0);
    h.advance(1000.0).click(ids::SYNC);
    assert_eq!(h.model().get(SELECT), 0.0);
}

#[test]
fn the_action_key_sends_on_press_with_shift() {
    let mut h = Harness::new(editor, 1.0);
    h.click(ids::INIT);
    h.advance(1000.0).click_with(ids::INIT, Modifiers::SHIFT);
    let sent: Vec<_> = h
        .engine_events()
        .into_iter()
        .filter(|e| matches!(e, EngineEvent::Action { .. }))
        .collect();
    assert_eq!(
        sent,
        [
            EngineEvent::Action { id: 9, value: 0.5 },
            EngineEvent::Action { id: 9, value: 1.0 },
        ]
    );
}
