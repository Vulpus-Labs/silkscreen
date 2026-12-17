---
id: "0043"
title: "test_host runs a block"
priority: medium
created: 2026-12-16
epic: E003
depends: []
---

## Summary

A CLAP plugin's tests need to set params, run audio through the plugin and
read the result. `test_host` loads the plugin but leaves port and buffer
set-up to the caller. vxn-free's four plugins each carry a 93-line
`tests/common/mod.rs` for it, the same but for the plugin's name.

## Acceptance criteria

- [x] `test_host` gains param events by CLAP id, reading a param's value,
      and running one stereo block at a given rate, with optional input
      for instruments.
- [x] Running several blocks without deactivating is possible, for state
      and latency tests.
- [x] Extra output ports can be read (`OUTPUT_PORTS`).
- [x] `gain-plugin`'s tests, and the template's if it has any, use it.

## Notes

vxn-free's `run`, `events`, `param` and `value` are the starting point.

## Close-out (2026-12-17)

`silkscreen_clap::test_host` gained `param`, `param_events`, `value`, `run`,
`run_instrument`, and `Running` with `Block` (several blocks without
deactivating, `with_output_ports` for `OUTPUT_PORTS`). `Running` ends with
`stop(&mut plugin)`; a `Drop` cannot deactivate because it has no plugin, so
dropping unstopped panics. Documented in design/hosts.md.

gain-plugin's `params.rs`, `state.rs`, `load.rs` and `licence.rs` use it, with
no assertion changed. `no_alloc.rs` (gain) and tone-plugin's `notes.rs` and
`ports.rs` keep their own set-up: they count allocations inside `process`,
and the helper allocates its port buffers per block. Note events got no
helper, since `notes.rs` was the only user and it counts allocations.
The template has no plugin tests. New tests: gain-plugin and tone-plugin
`tests/test_host.rs`.
