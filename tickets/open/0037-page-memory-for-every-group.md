---
id: "0037"
title: "The CLAP link remembers every page group"
priority: medium
created: 2026-12-16
epic: E003
depends: []
---

## Summary

The CLAP link keeps each page group's shown page, to tell an engine made
at re-activation. It has room for eight (`SHOWN_GROUPS`). With more, the
engine isn't told about the later groups and nothing reports it.

## Acceptance criteria

- [ ] The memory is sized from the layout's page groups when the link is
      made on the main thread. `SHOWN_GROUPS` is gone.
- [ ] A test with more than eight groups replays them all.
- [ ] `tests/no_alloc.rs` still passes.

## Notes

The existing test asserts that groups past the table aren't kept; it
changes with this. An event for a group the layout doesn't have is still
ignored rather than a panic on the audio thread.
