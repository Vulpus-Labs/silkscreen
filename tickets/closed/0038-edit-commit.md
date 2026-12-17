---
id: "0038"
title: "Edit::commit: one change as one gesture"
priority: high
created: 2026-12-16
epic: E003
depends: []
---

## Summary

Setting a param from a click takes `begin`, `set` and `end`. Plugins wrap
the three in a helper of their own, and silkscreen's bindings write them
out each time. `Edit::commit(p, plain)` and
`Edit::commit_normalized(p, normalized)` do it in one call.

## Acceptance criteria

- [x] Both methods, giving one undo step and one balanced host gesture.
- [x] Inside an open gesture on `p`, the value is set and the gesture is
      left open; a test covers it.
- [x] Setting a param to the value it has behaves as `begin`, `set`, `end`
      does now; a test pins it.
- [x] silkscreen's own bindings, table, drop-down and preset page use
      them, except where a gesture really spans events.
- [x] `design/model.md` names `commit` as the way to make a single change.

## Notes

`Edit::reset` is the nearest existing method. Several params in one step
remain `Edit::group` around several commits.

## Close-out (2026-12-16)

`Edit::commit` and `Edit::commit_normalized` landed in
`silkscreen-model`. With a gesture on `p` already open, `commit` only
sets the value and leaves the gesture open. Committing the current value
logs a begin and an end with no change and no undo step, as `begin`,
`set`, `end` does; tests pin both, plus the group case and a stepped and
a tapered param. `Edit::reset` now calls `commit`.

Converted: the 11 single-change sites in `binding.rs` (synced-knob
wheel, knob, fader, selector, toggle and radio), the `table.rs` choice,
toggle and wheel sites, `dropdown.rs`, `editor/presets.rs`,
`editor/live.rs` (note learn, `match_level`) and `preset_page.rs`.

Left: the drag `begin` calls (`DragStart` to `DragEnd`) in `binding.rs`
and `table.rs`; `Model::replay` (undo origin, bracket kept explicit).

One behaviour changed. A reset, wheel step or preset load on a param that
is being dragged used to close the drag's gesture, and the drag's own
`end` then panicked in debug builds. The gesture now stays open until the
drag ends
(`a_reset_during_a_drag_leaves_the_drag_to_end_its_gesture`).
