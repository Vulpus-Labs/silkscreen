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

- [x] `silkscreen::prelude` has what a plugin's editor crate needs to
      declare params, bind controls, and write a binding, widget or panel.
      Engine types stay in `silkscreen::bridge`.
- [x] The template and examples use it.
- [x] `set_widget` has its own doc comment, now on `set_licence`.
      `flush_engine` has its own, now on `mark_patch_load`.
- [x] `missing_docs` is tried on the `silkscreen` crate. Turn it on if the
      gaps are few; otherwise record the count here (71, left off).

## Notes

Choose the list by reading the imports of the template, the examples and
vxn-3. A prelude is easy to add to and hard to take from.

## Close-out (2026-12-17)

`silkscreen::prelude` (`crates/silkscreen/src/prelude.rs`) has the model
names (`Binding`, `BindingExt`, `Described`, `Dimmed`, `Edit`, `Model`,
`ParamIndex`, `ParamSpec`, `Taper`, `UiRequest`), the stock bindings, the
core control, event and layout names (with `RawKind`, which
`Panel::input` takes), and the editor names (`Editor`, `EditorState`,
`EditorWidget`, `EngineLink`, `GainReductionBar`, `GenerationTracker`,
`List`, `MeterSource`, `Panel`, `PluginUi`, `Reply`, `Theme`). It is
in grouped `pub use` lists. Left out for now: `Widget`, `Size`, `Point`,
`Row`, `Cell`, `Column`, `Folder`, `Place`, `Prompt`, `Update`, `Display`,
`DropPayload`, the preset stores, the panel placement functions,
tiny_skia types and engine types. The template and the examples' editor
crates use it; engine files keep their `bridge` imports.

Doc comments: `set_widget`, `set_licence`, `flush_engine` and
`mark_patch_load` in `editor/mod.rs` each have their own again. The same
fault was found once more, in `silkscreen-harness`: `Harness::raw`'s first
line sat on `Harness::cursor`.

`missing_docs` on the `silkscreen` crate reports 71 gaps, so it stays off:
editor/mod.rs 21, table.rs 14, random.rs 7, editor/presets.rs 6,
presets.rs 5, theme.rs 5, dialog.rs 3, library.rs 3, list.rs 2,
textfield.rs 2, browser.rs 1, panel.rs 1, prompt.rs 1. Five of those
files were being edited by other tickets.
