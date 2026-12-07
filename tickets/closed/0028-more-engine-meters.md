---
id: "0028"
title: "More engine meters: 4 is too few for a mixer"
priority: medium
created: 2026-12-07
depends: []
---

## Summary

Telemetry carries `ENGINE_METERS` (4) stereo engine meters, each a
peak since the reader last took it (`fetch_max` on the bits). A plugin
with a mixer needs one per channel strip and more: vxn-3 meters
fourteen voices, its reverb return, its bus input and its bus's gain
reduction, seventeen at once on one page.

Raise `ENGINE_METERS` to 32. The block grows by 56 words (224 bytes);
every offset after the engine peaks moves, so the web host's shared
buffer layout moves with it (the worklet reads offsets from the same
constants). `Engine::values` and the frame don't serve: values are the
latest written, so a drum's peak between two editor ticks is lost, and
the built-in `Meter` widget and `LevelCommand` read engine meters only.

## Acceptance criteria

- [x] `ENGINE_METERS` is 32; `Engine::meters` reports up to 32, and
      `MeterSource::Engine(n)` accepts `n < 32`.
- [x] The layout table in `design/engine-bridge.md` updated; the
      telemetry and web shared-buffer tests pass with the new offsets.
- [x] A harness test drives meter 31 and snapshots a meter showing it.
- [x] CHANGELOG: the telemetry block's size changed (nothing for a
      plugin to do). There are no upgrade notes yet (0006); the CHANGELOG
      entry carries it.

## Close-out (2026-12-07)

`ENGINE_METERS` is 32 (`silkscreen-bridge/src/telemetry.rs`); every
offset derives from the constants, so the native block, the web shared
buffer and the editor's per-tick read follow without other changes. The
block is 4,180 + 2 words with no frame, up from 4,124 + 2. The audio
side is unchanged in cost: `write_block` writes only the meters an
engine reports. The editor takes all 32 slots' peaks each tick (64
atomic swaps, up from 8); taking only the meters a control shows was
considered and left out, as `LevelCommand` reads any engine meter.

- `telemetry::tests::engine_meters_are_raised_and_taken_on_their_own`
  covers the last meter and one past it.
- `examples/widgets/tests/live.rs`: `a_meter_reads_the_last_engine_meter`
  shows meter 31 and matches `meter_engine@2x`, the same picture as
  meter 1.
- `design/engine-bridge.md`'s layout table updated (values at 68, scope
  at 84, frame seq at 4180).
- semver-checks: no update required.
