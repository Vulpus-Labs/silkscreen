//! Panels: overlays that take input before the controls beneath them
//!: menus, drop-down lists, the mod matrix, the preset browser.
//!
//! The view keeps a stack of open panels. While one is open, every
//! pointer event goes to the top panel when it falls inside it; a press
//! outside closes it and goes no further, and Esc closes it. The controls
//! beneath see nothing (they lose hover when the first panel opens).
//! Panels draw through the compositor's overlay layer, above the
//! controls and below any tooltip.

use std::cell::RefCell;
use std::rc::Rc;

use silkscreen_core::tiny_skia::{PixmapMut, Transform};
use silkscreen_core::{MouseCursor, Overlay, Point, RawKind, Rect, Size};

use crate::EditorState;

/// What a panel did with an input event.
pub enum Reply {
    /// Nothing changed.
    Ignored,
    /// Handled; the panel's rect is repainted.
    Handled,
    /// Handled; only these logical rects changed (a hover moving from
    /// row to row), so only they repaint.
    Repaint(Vec<Rect>),
    /// Close this panel.
    Close,
    /// Open another panel above this one (e.g. a cell's drop-down list),
    /// which takes input until it closes.
    Open(Box<dyn Panel>),
    /// Close this panel and open another in its place (a menu item that
    /// opens a submenu, a confirmation or a name field).
    Replace(Box<dyn Panel>),
}

impl std::fmt::Debug for Reply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Reply::Ignored => "Ignored",
            Reply::Handled => "Handled",
            Reply::Repaint(_) => "Repaint(..)",
            Reply::Close => "Close",
            Reply::Open(_) => "Open(..)",
            Reply::Replace(_) => "Replace(..)",
        })
    }
}

impl Reply {
    /// The reply for one event two parts of a panel each handled: what
    /// both changed. Opening, replacing and closing win, the first
    /// first; two repaints merge; any whole-panel repaint makes it whole.
    #[must_use]
    pub fn and(self, other: Reply) -> Reply {
        match (self, other) {
            (r @ (Reply::Close | Reply::Open(_) | Reply::Replace(_)), _)
            | (Reply::Ignored, r)
            | (r, Reply::Ignored)
            | (_, r @ (Reply::Close | Reply::Open(_) | Reply::Replace(_))) => r,
            (Reply::Repaint(mut a), Reply::Repaint(b)) => {
                a.extend(b);
                Reply::Repaint(a)
            }
            _ => Reply::Handled,
        }
    }

    /// A repaint of `rects`, or nothing if there are none.
    pub fn repaint(rects: Vec<Rect>) -> Reply {
        if rects.is_empty() {
            Reply::Ignored
        } else {
            Reply::Repaint(rects)
        }
    }
}

/// An overlay that takes input. Positions are logical, like the
/// faceplate's.
pub trait Panel {
    /// Logical bounds: input inside goes to the panel, and everything it
    /// draws stays inside.
    fn rect(&self) -> Rect;

    /// Paint through `transform` (logical → canvas pixels).
    fn draw(&self, canvas: &mut PixmapMut<'_>, transform: Transform);

    /// The mouse cursor at `pos`, inside the panel.
    fn cursor(&self, pos: Point) -> MouseCursor {
        let _ = pos;
        MouseCursor::Default
    }

    /// Handle pointer input inside the panel (and moves anywhere, so hover
    /// can follow the pointer out), keys, and the clock. A panel edits
    /// params through `state`, as bindings do, so changes reach the host
    /// and the engine.
    fn input(&mut self, event: &RawKind, state: &mut EditorState) -> Reply;

    /// A logical rect the panel paints over completely, if any: controls
    /// wholly behind it aren't repainted while it shows. Panels with a
    /// filled body give it, inset from their rounded corners.
    fn opaque(&self) -> Option<Rect> {
        None
    }

    /// Whether the panel takes typed text (a name or search field), and
    /// so wants every key. In a plugin, keys go to the host's window
    /// unless the top panel takes text: a DAW's shortcuts keep working
    /// while the editor is open.
    fn takes_text(&self) -> bool {
        false
    }

    /// Called on the top panel each tick, for news from outside its
    /// input: a host prompt's answer ([`crate::prompt`]). Replies as
    /// [`input`](Self::input) does.
    fn poll(&mut self, state: &mut EditorState) -> Reply {
        let _ = state;
        Reply::Ignored
    }

    /// Catch up with the model (e.g. host automation moved a value the
    /// panel shows). Called whenever the view syncs; say what to
    /// repaint. Panels that show no params needn't override it.
    fn update(&mut self, state: &EditorState) -> Update {
        let _ = state;
        Update::Unchanged
    }
}

/// Space kept between a placed panel and the window's edge.
const MARGIN: f32 = 2.0;
/// Space between a control and the panel opened beside it.
const GAP: f32 = 2.0;

/// A `size` panel centred in `window`, at least 2 units inside its
/// edges (where it is larger than the window, at its top left). The
/// position is rounded to whole units.
#[must_use]
pub fn centred(size: Size, window: Size) -> Rect {
    centred_on(Point::new(window.w / 2.0, window.h / 2.0), size, window)
}

/// A `size` panel centred on `centre`, kept inside `window` as
/// [`centred`] keeps it.
pub(crate) fn centred_on(centre: Point, size: Size, window: Size) -> Rect {
    let (w, h) = (size.w, size.h);
    let x = (centre.x - w / 2.0).clamp(MARGIN, (window.w - MARGIN - w).max(MARGIN));
    let y = (centre.y - h / 2.0).clamp(MARGIN, (window.h - MARGIN - h).max(MARGIN));
    Rect::new(x.round(), y.round(), w, h)
}

/// A `size` panel opened beside `control`: below it, or above it when
/// there is no room below, 2 units from it, with its left edge on the
/// control's and kept 2 units inside `window`. A panel taller than the
/// side it opens on (the roomier one, if neither holds it) shrinks to
/// that space, and one wider than the window to its width. The result
/// is finite, never has a negative size and starts inside the window.
///
/// To size a panel to the room there is (a list of whole rows), see
/// [`List::beside`](crate::list::List::beside).
#[must_use]
pub fn beside(control: Rect, size: Size, window: Size) -> Rect {
    let w = size.w.min(window.w - 2.0 * MARGIN).max(0.0);
    let r = stack(control, w, window, |space| {
        (size.h.min(space).max(0.0), space >= size.h)
    });
    let y = r.y.clamp(MARGIN, (window.h - MARGIN).max(MARGIN));
    Rect::new(r.x, y, r.w, r.h.min((window.h - MARGIN - y).max(0.0)))
}

/// A panel `w` wide above or below `control`, 2 units from it. `fit`
/// gives, for the vertical space on a side, the height to use there and
/// whether that is as much as is wanted. It goes below when it is, or
/// when there is no less room below than above; else above.
pub(crate) fn stack(control: Rect, w: f32, window: Size, fit: impl Fn(f32) -> (f32, bool)) -> Rect {
    let below = window.h - MARGIN - (control.bottom() + GAP);
    let above = control.y - GAP - MARGIN;
    let (h, enough) = fit(below);
    let (h, y) = if enough || below >= above {
        (h, control.bottom() + GAP)
    } else {
        let (h, _) = fit(above);
        (h, control.y - GAP - h)
    };
    let x = control.x.min(window.w - MARGIN - w).max(MARGIN);
    Rect::new(x, y, w, h)
}

/// What a panel's catch-up with the model ([`Panel::update`]) changed.
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    Unchanged,
    /// Only these logical rects (the rows whose values moved).
    Rects(Vec<Rect>),
    /// The whole panel.
    Whole,
}

impl From<bool> for Update {
    /// True for the whole panel.
    fn from(changed: bool) -> Self {
        if changed {
            Update::Whole
        } else {
            Update::Unchanged
        }
    }
}

/// A panel shared between the view (input) and the compositor (drawing).
pub(crate) type Shared = Rc<RefCell<Box<dyn Panel>>>;

/// Draws a shared panel as an overlay; `opaque` says whether the
/// editor's theme fills panels' bodies (an opaque background), so its
/// [`Panel::opaque`] can be trusted.
pub(crate) struct Drawn(pub Shared, pub bool);

impl Overlay for Drawn {
    fn rect(&self) -> Rect {
        self.0.borrow().rect()
    }

    fn draw(&self, canvas: &mut PixmapMut<'_>, transform: Transform) {
        self.0.borrow().draw(canvas, transform);
    }

    fn opaque(&self) -> Option<Rect> {
        if self.1 {
            self.0.borrow().opaque()
        } else {
            None
        }
    }
}

/// `r` inside its rounded corners: the body a filled panel surely
/// covers.
pub(crate) fn body(r: Rect) -> Option<Rect> {
    let inset = crate::theme::RADIUS;
    (r.w > 2.0 * inset && r.h > 2.0 * inset).then(|| {
        Rect::new(
            r.x + inset,
            r.y + inset,
            r.w - 2.0 * inset,
            r.h - 2.0 * inset,
        )
    })
}

/// Where an event lands with panels open.
pub(crate) enum Route {
    /// To the top panel.
    Panel,
    /// Close the top panel and drop the event.
    CloseTop,
    /// Drop it: the controls beneath are covered.
    Swallow,
}

/// Route `event` given the top panel's `rect`.
pub(crate) fn route(event: &RawKind, rect: Rect) -> Route {
    let inside = |p: silkscreen_core::Point| rect.contains(p);
    match event {
        RawKind::Key {
            key: silkscreen_core::Key::Escape,
            pressed: true,
            ..
        } => Route::CloseTop,
        RawKind::Key { .. } => Route::Panel,
        RawKind::PointerDown { pos, .. } if !inside(*pos) => Route::CloseTop,
        RawKind::PointerDown { .. } | RawKind::PointerUp { .. } | RawKind::PointerMove { .. } => {
            Route::Panel
        }
        RawKind::Wheel { pos, .. } if inside(*pos) => Route::Panel,
        _ => Route::Swallow,
    }
}

#[cfg(test)]
mod placement_tests {
    use super::*;
    use crate::list::{List, ROW_H};

    const WINDOW: Size = Size::new(400.0, 300.0);

    /// The drop-down's placement as it was before `List::beside`.
    fn old_drop_down(field: Rect, w: f32, rows: usize, window: Size) -> Rect {
        let rows = rows.clamp(1, 12) as f32;
        let below = window.h - 2.0 - (field.bottom() + 2.0);
        let above = field.y - 2.0 - 2.0;
        let fit = |space: f32| ((space - 6.0) / ROW_H).floor().clamp(1.0, rows);
        let (h, y) = if fit(below) >= rows.min(4.0) || below >= above {
            let h = fit(below) * ROW_H + 6.0;
            (h, field.bottom() + 2.0)
        } else {
            let h = fit(above) * ROW_H + 6.0;
            (h, field.y - 2.0 - h)
        };
        let x = field.x.min(window.w - 2.0 - w).max(2.0);
        Rect::new(x, y, w, h)
    }

    /// `centred_over` as it was before `panel::centred_on`.
    fn old_centred_over(over: Rect, w: f32, h: f32, window: Size) -> Rect {
        let x = (over.center().x - w / 2.0).clamp(2.0, (window.w - 2.0 - w).max(2.0));
        let y = (over.center().y - h / 2.0).clamp(2.0, (window.h - 2.0 - h).max(2.0));
        Rect::new(x.round(), y.round(), w, h)
    }

    #[test]
    fn drop_down_literal_rects() {
        let f = |x, y| Rect::new(x, y, 80.0, 16.0);
        // Near the top: below, all 5 rows.
        assert_eq!(
            List::beside(f(100.0, 4.0), 90.0, 5, WINDOW),
            Rect::new(100.0, 22.0, 90.0, 96.0)
        );
        // Near the bottom: above.
        assert_eq!(
            List::beside(f(100.0, 270.0), 90.0, 5, WINDOW),
            Rect::new(100.0, 270.0 - 2.0 - 96.0, 90.0, 96.0)
        );
        // Near the left and right edges: x kept 2 inside.
        assert_eq!(List::beside(f(-10.0, 100.0), 90.0, 3, WINDOW).x, 2.0);
        assert_eq!(List::beside(f(390.0, 100.0), 90.0, 3, WINDOW).x, 308.0);
        // Many rows (a drop-down passes at most 12): as many as fit.
        assert_eq!(
            List::beside(f(100.0, 4.0), 90.0, 12, WINDOW),
            Rect::new(100.0, 22.0, 90.0, 12.0 * ROW_H + 6.0)
        );
        // Few rows below the field but fewer than 4 fit: above.
        assert_eq!(
            List::beside(f(100.0, 230.0), 90.0, 8, WINDOW),
            Rect::new(100.0, 228.0 - (8.0 * ROW_H + 6.0), 90.0, 8.0 * ROW_H + 6.0)
        );
        // One row.
        assert_eq!(
            List::beside(f(100.0, 100.0), 90.0, 1, WINDOW),
            Rect::new(100.0, 118.0, 90.0, ROW_H + 6.0)
        );
    }

    #[test]
    fn drop_down_matches_the_old_arithmetic() {
        for window in [WINDOW, Size::new(200.0, 80.0), Size::new(90.0, 500.0)] {
            for rows in [1, 2, 3, 4, 5, 8, 12, 13, 40] {
                for w in [40.0, 90.0, 150.0] {
                    for fx in [-20.0, 0.0, 1.0, 50.0, 120.0, 190.0, 300.0, 399.0] {
                        for fy in [
                            -5.0, 0.0, 4.0, 40.0, 100.0, 150.0, 200.0, 240.0, 270.0, 299.0,
                        ] {
                            let field = Rect::new(fx, fy, 80.0, 16.0);
                            assert_eq!(
                                List::beside(field, w, rows.min(12), window),
                                old_drop_down(field, w, rows, window),
                                "{field:?} {w} {rows} {window:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dialogs_match_the_old_arithmetic() {
        for window in [WINDOW, Size::new(150.0, 100.0), Size::new(1000.0, 700.0)] {
            for (w, h) in [(120.0, 60.0), (301.0, 111.0), (500.0, 400.0)] {
                let all = Rect::new(0.0, 0.0, window.w, window.h);
                assert_eq!(
                    centred(Size::new(w, h), window),
                    old_centred_over(all, w, h, window)
                );
                for over in [
                    Rect::new(10.0, 20.0, 200.0, 100.0),
                    Rect::new(300.0, 250.0, 99.0, 51.0),
                ] {
                    assert_eq!(
                        crate::dialog::centred_over(over, w, h, window),
                        old_centred_over(over, w, h, window)
                    );
                }
            }
        }
        assert_eq!(
            centred(Size::new(100.0, 50.0), WINDOW),
            Rect::new(150.0, 125.0, 100.0, 50.0)
        );
        // Odd leftovers round, as before: (301 - 100) / 2 = 100.5 -> 101.
        assert_eq!(
            centred(Size::new(100.0, 50.0), Size::new(301.0, 200.0)).x,
            101.0
        );
    }

    #[test]
    fn beside_opens_below_or_above() {
        let size = Size::new(120.0, 100.0);
        let c = Rect::new(50.0, 20.0, 60.0, 16.0);
        assert_eq!(beside(c, size, WINDOW), Rect::new(50.0, 38.0, 120.0, 100.0));
        let c = Rect::new(50.0, 270.0, 60.0, 16.0);
        assert_eq!(
            beside(c, size, WINDOW),
            Rect::new(50.0, 168.0, 120.0, 100.0)
        );
        // Nearer the right edge than the panel is wide.
        let c = Rect::new(380.0, 100.0, 20.0, 16.0);
        assert_eq!(beside(c, size, WINDOW).x, 278.0);
        let c = Rect::new(-30.0, 100.0, 20.0, 16.0);
        assert_eq!(beside(c, size, WINDOW).x, 2.0);
    }

    #[test]
    fn placements_stay_sane_for_oversize_panels_and_edge_controls() {
        let sizes = [
            Size::new(50.0, 40.0),
            Size::new(399.0, 299.0),
            Size::new(1000.0, 1000.0),
            Size::new(0.0, 0.0),
        ];
        let window = WINDOW;
        for size in sizes {
            for cx in [-50.0, 0.0, 200.0, 390.0, 450.0] {
                for cy in [-50.0, 0.0, 150.0, 290.0, 350.0] {
                    let control = Rect::new(cx, cy, 20.0, 16.0);
                    let on_screen = control.x >= 0.0 && control.y >= 0.0;
                    let mut placed = vec![beside(control, size, window), centred(size, window)];
                    if on_screen {
                        placed.push(List::beside(control, size.w.min(window.w), 12, window));
                    }
                    for r in placed {
                        let ok = [r.x, r.y, r.w, r.h].iter().all(|v| v.is_finite());
                        assert!(ok, "{r:?}");
                        assert!(r.w >= 0.0 && r.h >= 0.0, "{r:?}");
                        assert!(r.x >= 0.0 && r.x <= window.w, "{r:?} {control:?}");
                        assert!(r.y >= 0.0 && r.y <= window.h, "{r:?} {control:?}");
                    }
                }
            }
        }
    }
}
