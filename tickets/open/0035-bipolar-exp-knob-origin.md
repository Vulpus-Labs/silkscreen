---
id: "0035"
title: "BipolarExp knobs fill from the centre"
priority: high
created: 2026-12-16
epic: E003
depends: []
---

## Summary

A knob on a param with `Taper::BipolarExp` fills from the low end, though
the taper's documentation says widgets draw it from the centre.
`ParamKnob::display` compares the taper with `Taper::Bipolar` only.

## Acceptance criteria

- [ ] `ParamKnob::display` uses `ParamSpec::is_bipolar`.
- [ ] A test covers both bipolar tapers and a linear one.
- [ ] No other code in the workspace lists the bipolar tapers for itself.
- [ ] CHANGELOG, under Fixed: plugins with such knobs re-bless snapshots.

## Notes

Reproduced on 0.6.0: for a param over -50..50 at 0, `display` gives origin
0.5 with `Bipolar` and 0.0 with `BipolarExp { mid: 20.0 }`.

`ParamFader` gives origin 0.0 for both. Faders draw a cap and not an arc,
so check whether any fader skin reads the origin before deciding that is
right, and record the answer here.
