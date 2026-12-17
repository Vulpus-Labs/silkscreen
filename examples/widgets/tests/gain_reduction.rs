//! The gain-reduction bar (design/engine-bridge.md) in an editor: it
//! fills from the top by the engine value, falls on the view's clock and
//! repaints only when it moves.

use silkscreen::core::EmbeddedRaster;
use silkscreen::model::binding::ParamKnob;
use silkscreen::{Binding, Editor, EditorState, GainReductionBar, Unbound};
use silkscreen_harness::{Harness, assert_snapshot};
use widgets::canvas::{self, ids};

/// The canvas faceplate with a bar in the curve's place, reading engine
/// value 3: 24 dB fills it, and it falls 6 dB a second.
fn editor(link: Box<dyn silkscreen::EngineLink>) -> Editor {
    let controls = canvas::Controls::<Box<dyn Binding>> {
        attack: Box::new(ParamKnob::new(widgets::ATTACK)),
        curve: Box::new(Unbound),
        decay: Box::new(ParamKnob::new(widgets::DECAY)),
    };
    let mut state = EditorState::new(
        &canvas::LAYOUT,
        &widgets::CANVAS_PARAMS,
        controls.into_array(),
        link,
    );
    state.set_widget(ids::CURVE, |_| {
        Box::new(
            GainReductionBar::new(3)
                .range_db(24.0)
                .release_db_per_s(6.0),
        )
    });
    Editor::new(state, Box::new(EmbeddedRaster::new(&canvas::FACEPLATE)))
}

fn repainted(h: &Harness) -> bool {
    let r = canvas::LAYOUT.control(ids::CURVE).rect.to_physical(1.0);
    h.last_damage().iter().any(|d| d.intersects(&r))
}

#[test]
fn the_bar_fills_from_the_top_by_the_engine_value() {
    let mut h = Harness::new(editor, 2.0);
    h.engine_value(3, -6.0).advance(16.0);
    assert_snapshot!(h, "gain_reduction_quarter@2x");
}

#[test]
fn the_bar_falls_with_time_and_then_rests() {
    let mut h = Harness::new(editor, 1.0);
    h.engine_value(3, -12.0).advance(16.0);
    h.snapshot();
    assert!(repainted(&h));
    // The engine value is back at zero: the bar falls 6 dB a second, so
    // is empty after two.
    h.engine_value(3, 0.0);
    for _ in 0..130 {
        h.advance(1000.0 / 60.0);
        h.snapshot();
    }
    h.advance(16.0);
    h.snapshot();
    assert!(!h.editor().needs_render(), "empty and at rest");
    h.advance(16.0);
    assert!(!h.editor().needs_render());
}
