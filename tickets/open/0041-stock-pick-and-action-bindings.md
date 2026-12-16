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

- [ ] A pick binding: param and position. `attach` checks that the param
      is stepped and has that position, and says how to fix it if not.
- [ ] An option to return to a given position when pressed while lit, for
      solo-like keys.
- [ ] An action binding: action id, a value, and optionally another value
      with Shift. It acts on press.
- [ ] Tests and the `widgets` example cover both.

## Notes

vxn-free's Glow-Up and Wesley have the first as `from_fn` closures;
vxn-3's audition keys are the second. vxn-3's pads combine a tab with an
action, which becomes a short wrapper after 0046.
