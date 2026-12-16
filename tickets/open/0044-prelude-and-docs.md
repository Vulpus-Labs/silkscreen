---
id: "0044"
title: "silkscreen::prelude, and doc comments on the right methods"
priority: medium
created: 2026-12-16
epic: E003
depends: []
---

## Summary

Writing a binding or widget takes imports from three places, because the
facade doesn't re-export `Edit`, `UiRequest`, `ControlEvent`,
`WidgetState` and others. Two doc comments have also ended up on the wrong
method in `editor/mod.rs`.

## Acceptance criteria

- [ ] `silkscreen::prelude` has what a plugin's editor crate needs to
      declare params, bind controls, and write a binding, widget or panel.
      Engine types stay in `silkscreen::bridge`.
- [ ] The template and examples use it.
- [ ] `set_widget` has its own doc comment, now on `set_licence`.
      `flush_engine` has its own, now on `mark_patch_load`.
- [ ] `missing_docs` is tried on the `silkscreen` crate. Turn it on if the
      gaps are few; otherwise record the count here.

## Notes

Choose the list by reading the imports of the template, the examples and
vxn-3. A prelude is easy to add to and hard to take from.
