---
id: "0051"
title: "Presets: a handle for the preset methods"
priority: medium
created: 2026-12-16
epic: E003
depends: ["0045"]
---

## Summary

31 of `EditorState`'s public methods are in `editor/presets.rs`: presets,
the library, random sounds and the services they use. Move them to handles from `state.presets()` and
`state.presets_mut()`.

## Acceptance criteria

- [ ] `Presets` (reading) and `PresetsMut` (changing) borrow the state.
      Methods lose the `preset` in their names where it repeats:
      `presets_mut().load(..)`, `presets().name()`.
- [ ] `EditorState` keeps no preset methods except the two handles.
- [ ] The browser, dialogs, preset bindings, hosts and harness use them.
- [ ] Upgrade notes have a table of old and new names.
- [ ] `design/presets.md` updated.

## Notes

Loading a preset changes the model and the engine as well as the preset
session, so the changing handle borrows the whole state rather than a
field of it.

The setters that 0048, 0049 and 0050 remove don't move here. Whichever
ticket lands later deletes them.
