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

- [ ] A public type holds the handling. It takes each `ControlEvent` and
      reports begin, a wanted position, reset or end to the binding.
- [ ] The binding can answer with the position it actually took, so a drag
      held at a limit responds at once when it turns back.
- [ ] `ParamKnob` and `ParamFader` are built on it, with their tests and
      snapshots unchanged.
- [ ] Tests show two custom bindings on it: one that snaps to steps in a
      mode set by another param, and one that moves a second param.
- [ ] `design/model.md` describes it.

## Notes

The knob drags by `drag_px`; the fader by its travel, with click to jump
from `FaderGeometry`. Make those parameters of one type if that stays
readable, or two types with the same reporting if it doesn't.
