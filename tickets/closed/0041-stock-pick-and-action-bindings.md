---
id: "0041"
title: "Stock bindings: pick one position, send an action"
priority: low
created: 2026-12-16
epic: E003
depends: ["0038"]
---

## Summary

Two bindings are written again by plugins: a key that sets a stepped param
to one position and is lit while it is there, and a key that sends
`UiRequest::Action`.

## Acceptance criteria

- [x] A pick binding: param and position. `attach` checks that the param
      is stepped and has that position, and says how to fix it if not.
- [x] An option to return to a given position when pressed while lit, for
      solo-like keys.
- [x] An action binding: action id, a value, and optionally another value
      with Shift. It acts on press.
- [x] Tests and the `widgets` example cover both.

## Notes

vxn-free's Glow-Up and Wesley have the first as `from_fn` closures;
vxn-3's audition keys are the second. vxn-3's pads combine a tab with an
action, which becomes a short wrapper after 0046.

## Close-out (2026-12-17)

Added `ParamPick` (param, position, optional `return_to`) and
`ActionButton` (id, value, optional `shift_value`, `tooltip`), exported
from `silkscreen-model` and `silkscreen`. Like `ParamRadio`, a pick
clicked while already lit makes no gesture (glow-up's closure made an empty
one). `ActionButton` acts on a Press of any mouse button, as vxn-3's
`Audition` does. Tests: `crates/silkscreen-model/tests/pick.rs`, and
`examples/widgets/tests/pick.rs`, which rebinds the existing button and an
action key rather than adding controls (no snapshots change).
