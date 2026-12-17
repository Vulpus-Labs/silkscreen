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

- [x] The memory is sized from the layout's page groups when the link is
      made on the main thread. `SHOWN_GROUPS` is gone.
- [x] A test with more than eight groups replays them all.
- [x] `tests/no_alloc.rs` still passes.

## Notes

The existing test asserts that groups past the table aren't kept; it
changes with this. An event for a group the layout doesn't have is still
ignored rather than a panic on the audio thread.

## Close-out (2026-12-17)

`Link::new` takes the layout's page-group count and keeps the shown
pages in a boxed slice of that length, allocated on the main thread in
`new_main_thread`; `SHOWN_GROUPS` is gone. An event for a group past
the count is still ignored. The link test for groups past the table now
checks that a group beyond the count is dropped, and a new test replays
twenty groups in full. design/engine-bridge.md and the changelog are
updated. No plugin-level test through `test_host`: the examples have at
most one page group, so none could exceed the old limit.
