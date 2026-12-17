---
id: "0036"
title: "The CLAP processor uses the bridge's event delivery"
priority: medium
created: 2026-12-16
epic: E003
depends: []
---

## Summary

`deliver` in `silkscreen-bridge`'s `side.rs` says which `Engine` hook each
`EngineEvent` calls. `Processor::drain_ui` in `silkscreen-clap` repeats the
same match. Use one.

## Acceptance criteria

- [x] The bridge exports the delivery (for instance
      `EngineEvent::deliver(self, engine)`), without allocating, and it
      builds with `--no-default-features`.
- [x] `drain_ui` calls it, and its own match is gone.
- [x] The match has no wildcard arm, so a new event fails to compile
      until it is handled.
- [x] `design/engine-bridge.md` says where delivery happens.

## Notes

`Link::ui_to_host` also matches on events, to tell the host about values
and gestures and to remember shown pages. That is different work and stays,
also without a wildcard.

## Close-out (2026-12-17)

`EngineEvent::deliver(self, engine)` in `silkscreen-bridge`'s `event.rs`
is now the one mapping from event to `Engine` hook, with an exhaustive
match and no wildcard. `EngineSide::apply_ui` (bridge) and
`Processor::drain_ui` (CLAP) call it; the private `deliver` and the
processor's own match are gone. Bridge tests check that each variant
reaches its hook with its values and that gesture brackets call none.
`design/engine-bridge.md` says where delivery happens, and the CHANGELOG
has an entry. It builds with `--no-default-features`.
