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

- [ ] `panel::centred(size, window)` and
      `panel::beside(control, size, window)` return rects. The second
      opens below the control, or above when there isn't room, as the
      drop-down does.
- [ ] The drop-down, browser and dialogs use them, with snapshots
      unchanged.
- [ ] Tests cover a control near each edge and a panel larger than the
      window.
- [ ] `design/overlays-and-text.md` names them.

## Notes

`centred_over` in `dialog.rs` and the drop-down's placement already do the
work privately; they differ in margins, which should become arguments or
be made the same deliberately. Leave the existing `centred` functions as
they are in 0.6.1.
