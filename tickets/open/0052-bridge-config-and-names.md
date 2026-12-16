---
id: "0052"
title: "BridgeConfig, and one name for each thing"
priority: medium
created: 2026-12-16
epic: E003
depends: ["0045"]
---

## Summary

Replace `bridge` and `bridge_with_frame`, and `telemetry` and
`telemetry_with_frame`, with one function each and a config. In the same
change, settle two names in the bridge.

## Acceptance criteria

- [ ] `BridgeConfig` has the ring capacity and snapshot size, with
      defaults. `bridge(initial, config)` is the only native constructor;
      `telemetry`, `SabLayout`, `sab_link` and `connect` follow suit.
- [ ] `EngineEvent`'s field is `param`, as in `ModelEvent` and
      `HostEvent`.
- [ ] The engine's frame is its *snapshot*: `Engine::snapshot`,
      `EditorState::engine_snapshot`, `PluginUi`'s option, the telemetry
      tap and reader, `MAX_SNAPSHOT` and the harness.
- [ ] The codec's bytes are unchanged, so its version is too.
- [ ] silkscreen's own matches over `EngineEvent` have no wildcard arm.
- [ ] `design/overview.md` gets a short glossary: frame, snapshot, page,
      page group, and the uses of "action".
- [ ] Upgrade notes list the renames.

## Notes

An engine that still defines `frame` after the rename fails to compile,
since the method is no longer in the trait, so no plugin loses its
snapshot silently.

`silkscreen-clap` has a private `MAX_CHANNELS` that counts port channels,
beside the bridge's public one that counts recorded channels. Rename the
private one.
