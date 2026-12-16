---
id: "0048"
title: "EditorSetup: the plugin's part of the editor"
priority: high
created: 2026-12-16
epic: E003
depends: ["0045"]
---

## Summary

Move what a plugin provides once (bindings, widgets, panels, theme, scope
and meter styles, meter sources, randomiser, random kinds) from `set_*`
calls on `EditorState` to a builder consumed when the state is made.

## Acceptance criteria

- [ ] `EditorSetup::new(bindings)` with a by-value method for each item
      above. The matching `set_*` methods on `EditorState` are gone.
- [ ] `EditorState::new` takes the set-up, layout, specs and link.
- [ ] A widget maker receives its control's `ControlSpec` as well as the
      state, so one maker can serve several controls.
- [ ] Naming a control twice, or one that isn't in the layout, panics with
      the control's SVG id and the fix, as `attach` failures do.
- [ ] Tests that set things on a running state use the builder.
- [ ] `design/faceplates.md` and `overview.md` updated.

## Notes

Check first whether any plugin or test changes the theme or a widget while
the editor runs. If one has a real reason, keep that method and say why in
its docs.

Registering a widget twice replaces the first today, so a plugin relying
on that needs a line in the upgrade notes.
