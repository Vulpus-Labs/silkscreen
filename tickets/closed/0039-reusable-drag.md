---
id: "0039"
title: "Knob and fader dragging, reusable by custom bindings"
priority: medium
created: 2026-12-16
epic: E003
depends: []
---

## Summary

A binding that changes only what a knob or fader position *means* has to
rewrite all its handling: drag, fine drag, click to jump, wheel and reset.
Examples are a cutoff that snaps to notes in one mode, and a pair of
faders where moving one pushes the other. Extract the handling so that a
binding supplies only the meaning.

## Acceptance criteria

- [x] A public type holds the handling. It takes each `ControlEvent` and
      reports begin, a wanted position, reset or end to the binding.
- [x] The binding can answer with the position it actually took, so a drag
      held at a limit responds at once when it turns back.
- [x] `ParamKnob` and `ParamFader` are built on it, with their tests and
      snapshots unchanged.
- [x] Tests show two custom bindings on it: one that snaps to steps in a
      mode set by another param, and one that moves a second param.
- [x] `design/model.md` describes it.

## Notes

The knob drags by `drag_px`; the fader by its travel, with click to jump
from `FaderGeometry`. Make those parameters of one type if that stays
readable, or two types with the same reporting if it doesn't.

## Close-out (2026-12-17)

`Travel` (in `silkscreen-model`'s `binding.rs`, re-exported from the
`silkscreen` facade and the prelude) holds the handling. `Travel::knob()`
drags by `drag_px`; `Travel::fader()` drags by its track and jumps on a
click on it, taking the track in `attach(control)`: one type, the two
differing only there. `on_event(event, position)` takes where the
control stands, which need not be a param's normalized value, and
returns a `Move`: `Begin`, `Set(position)`, `End`, `Commit(position)` or
`Reset`, each named for the `Edit` method a one-param binding calls.
`hold(position)` answers a `Set` the binding stopped short of; a binding
that snaps doesn't answer, and the drag goes on from the unsnapped
position. `steps` makes the wheel move one step a line, and `dragging()`
lets a binding keep a mode for the length of a drag.

`ParamKnob` and `ParamFader` are built on it, their public fields copied
into it at each event so changes after construction still apply.
`SyncedKnob` drives its division through it, which removed its own copy
of the arithmetic. Their tests and snapshots are unchanged. A throwaway
harness drove the old and new `ParamKnob`, `ParamFader` and `SyncedKnob`
with 3.4 million random events (drags, fine switching, presses on and off
the cap, clicks, wheels during drags, host changes, field changes, five
param shapes, attached or not) and found no difference in values, log
events, gestures, display or undo history.

`tests/travel.rs` has the two custom bindings: a knob that snaps to
semitones while another param says so, and a fader that carries a
second param at a fixed distance, with the hold at the limit, the lazy
second gesture and one undo step. It also covers the stock knob's and
fader's edge cases (a wheel, reset or state load during a drag; a press
on the track that becomes a drag; fine switched mid-drag on a fader).
`design/model.md` describes it under Knob and fader handling.
