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

- [ ] `test_host` gains param events by CLAP id, reading a param's value,
      and running one stereo block at a given rate, with optional input
      for instruments.
- [ ] Running several blocks without deactivating is possible, for state
      and latency tests.
- [ ] Extra output ports can be read (`OUTPUT_PORTS`).
- [ ] `gain-plugin`'s tests, and the template's if it has any, use it.

## Notes

vxn-free's `run`, `events`, `param` and `value` are the starting point.
