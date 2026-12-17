//! Widgets that see the editor ([design/faceplates.md]): a plugin's canvas
//! control, and the built-in scope, meters and preset field.
//!
//! A core [`Widget`] draws from its control's [`WidgetState`] alone, and
//! repaints when a param its binding names changes. An [`EditorWidget`]
//! also catches up with the editor each time the view syncs (live
//! telemetry, the preset's name, several params at once) and says when
//! that needs a repaint. That is the one way display-only content
//! damages itself.
//!
//! [design/faceplates.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/faceplates.md

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use silkscreen_core::telemetry::{Meter, MeterReading, MeterStyle, Scope, ScopeStyle, ScopeTrace};
use silkscreen_core::tiny_skia::{Color, Paint, PixmapMut, Transform};
use silkscreen_core::{ControlId, Rect, Widget, WidgetState};

use crate::EditorState;

/// A control's widget that reads the editor. Give one to a control with
/// [`EditorState::set_widget`].
pub trait EditorWidget {
    /// Catch up with `state`: copy what [`draw`](Self::draw) needs, and
    /// return true if the control should repaint. Called whenever the
    /// view syncs, so keep it cheap; widgets that show only their
    /// binding's display needn't override it.
    fn update(&mut self, state: &EditorState) -> bool {
        let _ = state;
        false
    }

    /// Paint the control occupying logical `rect`, as
    /// [`Widget::draw`] does. `state` is the binding's display, with the
    /// view's hover, press and focus.
    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    );
}

/// Remembers the last generation of an editor feed that a widget saw
/// (design/engine-bridge.md), so its `update` can tell new telemetry from
/// old. Keep one per feed.
///
/// ```
/// let mut seen = silkscreen::widget::GenerationTracker::new();
/// assert!(seen.is_new(7), "the first is always new");
/// assert!(!seen.is_new(7));
/// assert!(seen.is_new(8));
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GenerationTracker {
    seen: Option<u64>,
}

impl GenerationTracker {
    /// A tracker that has seen nothing.
    pub const fn new() -> Self {
        Self { seen: None }
    }

    /// Whether `generation` differs from the last one given; remembers
    /// it. The first call is always new.
    pub fn is_new(&mut self, generation: u64) -> bool {
        let new = self.seen != Some(generation);
        self.seen = Some(generation);
        new
    }
}

/// Redraw once the depth drawn is this far (dB) from the depth held.
const GR_REDRAW_DB: f32 = 0.05;

/// A gain-reduction bar (design/engine-bridge.md): one engine value, the
/// compressor's gain in dB (zero or negative; -6.0 is 6 dB of reduction),
/// drawn as a bar filling its control's rect from the top. It rises to a
/// deeper value at once and falls at a set rate, timed by
/// [`EditorState::now_ms`], so the fall goes on between engine values.
/// Register one with [`EditorState::set_widget`].
///
/// It asks for a repaint when the depth shown would move by about
/// 0.05 dB, measured from what was last drawn, so a slow fall still
/// reaches the screen, and it always settles at an empty bar.
///
/// ```ignore
/// state.set_widget(ids::GR, |_| Box::new(GainReductionBar::new(0).range_db(18.0)));
/// ```
#[derive(Debug, Clone)]
pub struct GainReductionBar {
    slot: usize,
    range_db: f32,
    release_db_per_s: f32,
    color: Color,
    /// The depth (dB) held now.
    depth: f32,
    /// The depth (dB) last drawn.
    drawn: f32,
    last_ms: Option<f64>,
}

impl GainReductionBar {
    /// A bar reading engine value `slot`, with a range of 24 dB, a release
    /// of 20 dB a second and a red fill.
    pub fn new(slot: usize) -> Self {
        Self {
            slot,
            range_db: 24.0,
            release_db_per_s: 20.0,
            color: Color::from_rgba8(0xe2, 0x26, 0x2e, 0xff),
            depth: 0.0,
            drawn: 0.0,
            last_ms: None,
        }
    }

    /// The reduction (dB) that fills the whole rect.
    pub fn range_db(mut self, db: f32) -> Self {
        self.range_db = db;
        self
    }

    /// How fast the bar falls, in dB a second.
    pub fn release_db_per_s(mut self, rate: f32) -> Self {
        self.release_db_per_s = rate;
        self
    }

    /// The fill colour.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Take `value` (dB) at `now_ms`; true if the bar should repaint.
    fn step(&mut self, value: f32, now_ms: f64) -> bool {
        let target = if value.is_finite() {
            (-value).max(0.0)
        } else {
            0.0
        };
        let dt = self.last_ms.map_or(0.0, |t| (now_ms - t).max(0.0)) as f32;
        self.last_ms = Some(now_ms);
        self.depth = if target >= self.depth {
            target
        } else {
            (self.depth - self.release_db_per_s.max(0.0) * dt / 1000.0).max(target)
        };
        let moved = (self.depth - self.drawn).abs() >= GR_REDRAW_DB
            || (self.depth == 0.0 && self.drawn != 0.0);
        if moved {
            self.drawn = self.depth;
        }
        moved
    }
}

impl EditorWidget for GainReductionBar {
    fn update(&mut self, state: &EditorState) -> bool {
        let value = state
            .engine_values()
            .0
            .get(self.slot)
            .copied()
            .unwrap_or(0.0);
        self.step(value, state.now_ms())
    }

    fn draw(&self, canvas: &mut PixmapMut<'_>, rect: Rect, transform: Transform, _: &WidgetState) {
        let fraction = (self.drawn / self.range_db).clamp(0.0, 1.0);
        if fraction.is_nan() || fraction <= 0.0 {
            return;
        }
        let Some(fill) =
            silkscreen_core::tiny_skia::Rect::from_xywh(rect.x, rect.y, rect.w, rect.h * fraction)
        else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(self.color);
        canvas.fill_rect(fill, &paint, transform, None);
    }
}

/// An editor widget shared between the view (updates) and the
/// compositor (drawing).
pub(crate) type Shared = Rc<RefCell<Box<dyn EditorWidget>>>;

/// Draws a shared editor widget as a core widget.
pub(crate) struct Drawn(pub Shared);

impl Widget for Drawn {
    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    ) {
        self.0.borrow().draw(canvas, rect, transform, state);
    }
}

/// The scope control (design/engine-bridge.md): the editor's latest trace.
pub(crate) struct LiveScope {
    scope: Scope,
    trace: ScopeTrace,
    /// The trace generation last copied.
    seen: GenerationTracker,
}

impl LiveScope {
    pub fn new(style: ScopeStyle) -> Self {
        let trace = ScopeTrace::default();
        Self {
            scope: Scope::new(style, Rc::clone(&trace)),
            trace,
            seen: GenerationTracker::new(),
        }
    }
}

impl EditorWidget for LiveScope {
    fn update(&mut self, state: &EditorState) -> bool {
        let (trace, generation) = state.scope_trace();
        if !self.seen.is_new(generation) {
            return false;
        }
        let mut copy = self.trace.borrow_mut();
        copy.clear();
        copy.extend_from_slice(trace);
        true
    }

    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    ) {
        self.scope.draw(canvas, rect, transform, state);
    }
}

/// A meter control (design/engine-bridge.md): its source's latest reading.
pub(crate) struct LiveMeter {
    control: ControlId,
    meter: Meter,
    reading: Rc<Cell<MeterReading>>,
    seen: GenerationTracker,
}

impl LiveMeter {
    pub fn new(control: ControlId, style: MeterStyle) -> Self {
        let reading = Rc::default();
        Self {
            control,
            meter: Meter::new(style, Rc::clone(&reading)),
            reading,
            seen: GenerationTracker::new(),
        }
    }
}

impl EditorWidget for LiveMeter {
    fn update(&mut self, state: &EditorState) -> bool {
        let Some((reading, generation)) = state.meter_reading(self.control) else {
            return false;
        };
        if !self.seen.is_new(generation) {
            return false;
        }
        self.reading.set(reading);
        true
    }

    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    ) {
        self.meter.draw(canvas, rect, transform, state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tracker_calls_the_first_generation_new_then_only_changes() {
        let mut t = GenerationTracker::new();
        assert!(t.is_new(0));
        assert!(!t.is_new(0));
        assert!(t.is_new(3));
        assert!(!t.is_new(3));
        assert!(t.is_new(2), "any different generation is new");
    }

    #[test]
    fn the_bar_rises_at_once() {
        let mut bar = GainReductionBar::new(0);
        assert!(!bar.step(0.0, 0.0));
        assert!(bar.step(-12.0, 10.0));
        assert_eq!(bar.depth, 12.0);
        assert!(bar.step(-20.0, 11.0));
        assert_eq!(bar.depth, 20.0);
    }

    #[test]
    fn the_bar_falls_at_its_release_rate() {
        let mut bar = GainReductionBar::new(0).release_db_per_s(10.0);
        bar.step(-12.0, 0.0);
        assert!(bar.step(0.0, 500.0), "5 dB in half a second");
        assert!((bar.depth - 7.0).abs() < 1e-4);
        // It stops at a shallower value.
        assert!(bar.step(-6.0, 1500.0));
        assert!((bar.depth - 6.0).abs() < 1e-4);
        // Time going backwards doesn't move it.
        assert!(!bar.step(-6.0, 100.0));
        assert!((bar.depth - 6.0).abs() < 1e-4);
    }

    #[test]
    fn a_slow_release_still_reaches_the_screen_and_settles() {
        // 0.5 dB a second, ticked at 60 Hz: each step is far under the
        // redraw threshold.
        let mut bar = GainReductionBar::new(0).release_db_per_s(0.5);
        bar.step(-1.0, 0.0);
        let mut redraws = 0;
        let mut t = 0.0;
        while bar.drawn > 0.0 {
            t += 1000.0 / 60.0;
            if bar.step(0.0, t) {
                redraws += 1;
            }
            assert!(t < 10_000.0, "never settled");
        }
        assert!(redraws >= 15, "{redraws} redraws over a 1 dB fall");
        assert_eq!(bar.depth, 0.0);
        assert!(!bar.step(0.0, t + 16.0), "at rest, nothing to draw");
    }

    #[test]
    fn nan_and_infinity_read_as_no_reduction() {
        let mut bar = GainReductionBar::new(0);
        bar.step(-6.0, 0.0);
        assert!(bar.step(f32::NAN, 10_000.0));
        assert_eq!(bar.depth, 0.0);
        bar.step(f32::NEG_INFINITY, 10_001.0);
        assert_eq!(bar.depth, 0.0);
        assert!(!bar.step(f32::NAN, 10_002.0));
    }

    #[test]
    fn positive_values_are_no_reduction() {
        let mut bar = GainReductionBar::new(0);
        assert!(!bar.step(3.0, 0.0));
        assert_eq!(bar.depth, 0.0);
    }
}
