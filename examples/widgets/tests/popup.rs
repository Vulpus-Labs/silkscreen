//! A pop-up page group opens a page above the panel from its tab, and
//! closes on Escape, a press outside it or its tab again
//! (design/faceplates.md).

use silkscreen::core::{Key, Modifiers, Point, RawKind};
use silkscreen_harness::{Harness, assert_snapshot};
use widgets::popup::{self, ids, tabs};
use widgets::{AMOUNT, FIRST_ON, SECOND_ON, TIME};

fn harness() -> Harness {
    Harness::new(widgets::popup_editor, 2.0)
}

fn escape(h: &mut Harness) {
    h.raw(RawKind::Key {
        key: Key::Escape,
        mods: Modifiers::NONE,
        pressed: true,
    });
}

fn shown(h: &Harness) -> u16 {
    h.editor().state().shown_pages()[0]
}

#[test]
fn the_build_finds_a_popup_group_whose_page_0_is_closed() {
    let group = &popup::LAYOUT.pages[usize::from(popup::page_groups::EDIT)];
    assert!(group.popup);
    assert_eq!((group.pages.len(), group.page_count()), (2, 3));
    assert!(group.art(0).is_none(), "closed has no art");
    assert!(group.art(1).is_some() && group.art(2).is_some());
    assert_eq!(tabs::EDIT, [ids::EDIT_1, ids::EDIT_2]);
    let page = |id| popup::LAYOUT.control(id).page.map(|p| (p.group, p.page));
    assert_eq!(page(ids::TIME), Some((0, 1)));
    assert_eq!(page(ids::SECOND_ON), Some((0, 2)));
    assert_eq!(page(ids::AMOUNT), None);
}

#[test]
fn a_tab_opens_its_page_above_the_panel_and_closing_restores_it() {
    let mut h = harness();
    assert_eq!(shown(&h), 0);
    assert_snapshot!(h, "popup_closed@2x");
    h.click(ids::EDIT_1);
    assert_eq!(shown(&h), 1);
    assert_snapshot!(h, "popup_1@2x");
    h.click(ids::EDIT_2);
    assert_eq!(shown(&h), 2, "another tab switches page");
    assert_snapshot!(h, "popup_2@2x");
    h.click(ids::EDIT_2);
    assert_eq!(shown(&h), 0, "its own tab closes it");
    assert_snapshot!(h, "popup_closed@2x");
}

#[test]
fn controls_under_an_open_popup_take_no_input() {
    let mut h = harness();
    let knob = h.centre(ids::AMOUNT);
    h.click(ids::EDIT_2);
    h.drag_from(knob, -40.0);
    assert_eq!(h.model().get(AMOUNT), 0.5, "covered by the pop-up");
    escape(&mut h);
    h.drag_from(knob, -40.0);
    assert!(h.model().get(AMOUNT) > 0.5, "moves once closed");
}

#[test]
fn a_popups_own_controls_work() {
    let mut h = harness();
    h.click(ids::EDIT_1);
    h.drag(ids::TIME, -40.0);
    assert!(h.model().get(TIME) > 0.25);
    h.click(ids::EDIT_2).click(ids::SECOND_ON);
    assert_eq!(h.model().get(SECOND_ON), 1.0);
    assert_eq!(shown(&h), 2, "still open");
}

#[test]
fn a_press_outside_closes_it_and_goes_no_further() {
    let mut h = harness();
    h.click(ids::EDIT_1);
    h.click(ids::FIRST_ON);
    assert_eq!(shown(&h), 0);
    assert_eq!(h.model().get(FIRST_ON), 1.0, "the switch didn't flip");
    h.click(ids::FIRST_ON);
    assert_eq!(h.model().get(FIRST_ON), 0.0, "closed, it does");
    // A press on bare panel inside the pop-up keeps it open.
    h.click(ids::EDIT_1).click_at(Point::new(200.0, 140.0));
    assert_eq!(shown(&h), 1);
}

#[test]
fn escape_closes_it() {
    let mut h = harness();
    h.click(ids::EDIT_2);
    escape(&mut h);
    assert_eq!(shown(&h), 0);
}

#[test]
fn a_popup_isnt_saved_as_ui_state() {
    let mut h = harness();
    h.click(ids::EDIT_1);
    assert_eq!(h.editor().state().ui_state(), []);
    let mut restored = harness();
    restored
        .editor_mut()
        .state
        .restore_ui_state(&[("page.edit".to_owned(), "1".to_owned())]);
    assert_eq!(shown(&restored), 0, "a pop-up opens closed");
}

#[test]
fn a_knob_under_the_popup_doesnt_repaint_while_covered() {
    let mut h = harness();
    h.click(ids::EDIT_1).advance(16.0);
    h.snapshot();
    h.host_change(AMOUNT, 0.9).advance(16.0);
    h.snapshot();
    let knob = popup::LAYOUT.control(ids::AMOUNT).rect.to_physical(2.0);
    assert!(
        h.last_damage().iter().all(|d| !d.intersects(&knob)),
        "{:?}",
        h.last_damage()
    );
    assert_snapshot!(h, "popup_1@2x");
}
