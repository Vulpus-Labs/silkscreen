---
id: "0040"
title: "Telemetry change tracking and a gain-reduction bar"
priority: medium
created: 2026-12-16
epic: E003
depends: []
---

## Summary

Each widget that draws telemetry keeps the last generation it saw and
compares it. Several plugins also carry the same gain-reduction bar: a
value slot in dB, which rises at once, falls at a set rate and fills from
the top. Provide both.

## Acceptance criteria

- [x] A small type answers "is this generation new?" and remembers it.
      `LiveScope`, `LiveMeter` and the `widgets` example use it.
- [x] A `GainReductionBar` widget takes a value slot, range, release rate
      and colour. It redraws only when it moves by a visible amount.
- [x] Tests: instant attack, timed release, no redraw at rest, and a
      snapshot.
- [x] `design/engine-bridge.md` mentions both.

## Notes

A segmented gain-reduction meter fed from a meter slot (vxn-3's) is a
different drawing and stays in its plugin; it can use the tracker.

## Close-out (2026-12-17)

Added `GenerationTracker` (`is_new`) and `GainReductionBar` in
`silkscreen::widget`, re-exported at the crate root. `LiveScope`,
`LiveMeter` and the widgets example's `Curve` use the tracker. The bar
compares against the depth last drawn, not the previous update, so slow
releases reach the screen and settle at zero; non-finite values read as
no reduction. Defaults: range 24 dB, release 20 dB/s, red fill.
Unit tests cover attack, timed and slow release, rest, NaN; a harness
test (`examples/widgets/tests/gain_reduction.rs`) registers a bar on the
canvas faceplate's curve control, with one new snapshot. No existing
snapshot changed. `design/engine-bridge.md` describes both.
