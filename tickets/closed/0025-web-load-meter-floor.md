---
id: "0025"
title: "Web: the CPU meter says when a load is below what its clock resolves"
priority: medium
created: 2026-12-03
epic: E001
depends: []
---

## Summary

Chrome gives an AudioWorklet `Date.now()` alone, in whole milliseconds,
against a 2.67 ms quantum. The meter averages whole-millisecond
differences on the grounds that quanta start at phases unrelated to the
clock's ticks, but Chrome renders quanta in bursts on the device's
callback, and at light loads the readings are noise: a synth reads 3–4%
idle and 0–0.5% playing, where the engine measures 0.2% and 0.5%
natively. Above a few percent they are plausible. A finer clock costs a
spinning worker, a core, which is too much.

## Acceptance criteria

- [x] The meter knows its clock's resolution: fine where the worklet has
      `performance.now()`, a millisecond where it has only `Date.now()`.
- [x] With the coarse clock, a load below 5% reads "CPU < 5%"; above it,
      the figure, as now.
- [x] `design/hosts.md` says so.

## Close-out (2026-12-03)

`clock()` returns the clock and its floor (0 for `performance.now()`,
`COARSE_FLOOR`, 5%, for `Date.now()`); the worklet posts the floor with
each load, `onLoad` gets it as a second argument, and `loadReadout`
shows "CPU < 5%" below it. In headless Chrome a synth reads "CPU < 5%"
idle and with four notes, and 13–19% at 128 lanes. `design/hosts.md`,
"The CPU meter".
