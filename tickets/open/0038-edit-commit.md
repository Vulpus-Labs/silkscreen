---
id: "0038"
title: "Edit::commit: one change as one gesture"
priority: high
created: 2026-12-16
epic: E003
depends: []
---

## Summary

Setting a param from a click takes `begin`, `set` and `end`. Plugins wrap
the three in a helper of their own, and silkscreen's bindings write them
out each time. `Edit::commit(p, plain)` and
`Edit::commit_normalized(p, normalized)` do it in one call.

## Acceptance criteria

- [ ] Both methods, giving one undo step and one balanced host gesture.
- [ ] Inside an open gesture on `p`, the value is set and the gesture is
      left open; a test covers it.
- [ ] Setting a param to the value it has behaves as `begin`, `set`, `end`
      does now; a test pins it.
- [ ] silkscreen's own bindings, table, drop-down and preset page use
      them, except where a gesture really spans events.
- [ ] `design/model.md` names `commit` as the way to make a single change.

## Notes

`Edit::reset` is the nearest existing method. Several params in one step
remain `Edit::group` around several commits.
