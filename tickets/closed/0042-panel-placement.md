---
id: "0042"
title: "Placing panels: centred, and beside a control"
priority: low
created: 2026-12-16
epic: E003
depends: []
---

## Summary

Plugins centre dialogs and place lists with their own arithmetic.
`PresetBrowser::centred` returns a `Rect`, `Unlock::centred` returns a
dialog, and `Confirm` and `SaveAs` give only a `SIZE`.

## Acceptance criteria

- [x] `panel::centred(size, window)` and
      `panel::beside(control, size, window)` return rects. The second
      opens below the control, or above when there isn't room, as the
      drop-down does.
- [x] The drop-down, browser and dialogs use them, with snapshots
      unchanged. (The browser keeps its 8-unit margin and shrinking in
      `PresetBrowser::centred`; its dialogs go through the shared code.)
- [x] Tests cover a control near each edge and a panel larger than the
      window.
- [x] `design/overlays-and-text.md` names them.

## Notes

`centred_over` in `dialog.rs` and the drop-down's placement already do the
work privately; they differ in margins, which should become arguments or
be made the same deliberately. Leave the existing `centred` functions as
they are in 0.6.1.

## Close-out (2026-12-17)

Landed `panel::centred(size, window)`, `panel::beside(control, size,
window)` and `List::beside(control, width, rows, window)`. The last
exists because the drop-down shrinks its list to whole rows and picks the
side by `min(rows, 4)`, which a fixed-size `beside` cannot say; plugins
that open their own `List` need it too. `beside` and `List::beside` share
one crate-private side-choosing function. The drop-down, `Unlock::centred`
and the browser's dialogs (via `centred_over`) now use the shared code;
tests pin their rects against a copy of the old arithmetic over a grid of
positions, and the snapshots are unchanged.

Left as they were, because adopting the shared code would move them:
`PresetBrowser::centred` (8-unit margin, shrinks to fit), and the table's
cell menu in `table.rs` (1-unit gap, below only when every row fits, its
own width rule). `beside`, unlike a list, also shrinks a panel taller
than the room on its side.
