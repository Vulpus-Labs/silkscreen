---
id: "0031"
title: "A live widget on a hidden page repaints over the shown one"
priority: medium
created: 2026-12-08
epic: none
depends: []
---

## Summary

A live widget (a meter) on a page that isn't shown still damages its
rect every time its reading changes. The editor's live-widget loop
(`editor/mod.rs`, `self.live`) calls `Compositor::damage_control` for
every widget whose `update` reports news. `damage_control` skips
controls hidden behind an opaque overlay, but not controls on a page
that isn't shown. So the compositor repaints that rect on whatever
page is shown, once a frame while the meter moves.

That repaint should be invisible, but it isn't: where the rect cuts
through a shown control, the repainted pixels come back a level or two
off a full render. vxn-3 found it (its ticket 0033). A voice page's
OUT meter overlapped knobs on the mixer page, and the mixer's snapshot,
taken after visiting a voice page and coming back, differed from a
fresh render in 4 pixels along one knob's anti-aliased edge. Shortening
the meter so it no longer overlapped fixed the snapshot.

## Acceptance criteria

- [ ] `damage_control` damages nothing for a control on a page that
      isn't shown (`ControlSpec::is_shown`). A test with two pages
      checks that a hidden control's damage paints nothing.
- [ ] Showing a page still repaints its live widgets with their current
      readings: a reading that changed while the page was hidden shows
      when the page is shown.
- [ ] A partial repaint whose rect cuts through a shown control matches
      a fresh full render pixel for pixel, at 1× and 2×. Either it
      passes as it is (and the first criterion was the whole fix), or
      the cause is found and fixed. `repaint_matches_a_fresh_full_render`
      damages a whole control, so it doesn't cover this case.

## Notes

- `render` draws each damage rect with a 1-pixel margin, then copies
  out the rect, so that a shape just outside the scratch pixmap isn't
  anti-aliased short. This case is different: a knob extends well past
  the margin, and the rect's edge falls across it. A guess, not
  checked: the scratch transform's offset, `-(s.x)`, rounds the path
  differently than a full-frame render does.
- Besides the stray pixels, a hidden meter costs a repaint each frame
  for nothing. A mixer with a meter per voice page pays that once for
  every voice.
- To reproduce in vxn-3 at `b712fe5`: in `crates/vxn3/layout.rs`, give
  the voice OUT meter the voice section's full height again (start it
  at the section's top, not at `by + 140.0`). Then `page_00_1x`, which
  vxn-3's editor test renders after showing `page_01`–`page_14` in
  turn, differs from a fresh render of the mixer page.
