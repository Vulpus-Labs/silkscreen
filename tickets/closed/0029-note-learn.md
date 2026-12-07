---
id: "0029"
title: "Note learn: a button arms a note param; the next note-on sets it"
priority: medium
created: 2026-12-07
epic: none
depends: []
---

## Summary

A drum machine maps each voice to a note and wants MIDI learn: arm a
voice, play a note. The editor never sees notes (they go straight to
the engine), plugin code has no per-tick hook, and a binding edits only
in response to its control. So nothing in a plugin can turn a played note
into an undoable edit.

The engine reports its latest note-on as an engine value; the editor
watches that slot while a learn is armed and sets the param when it
changes. Additive only: no `UiRequest` variant, no telemetry layout change.

## Acceptance criteria

- [x] `silkscreen_bridge::LastNote`: an engine's latest note-on as an
      engine value, `count × 128 + key`, exact in `f32`, so a repeat of
      the same key is a change.
- [x] `Learning { param, source }`, `Model::learning`,
      `Edit::set_learning`: one learn waits at a time; arming records
      nothing.
- [x] `LearnButton` on a `button.<name>`: a click arms, a second
      cancels; its lamp lights while waiting; its tooltip says what a
      click does. A slot past `ENGINE_VALUES` fails at attach, naming
      the fix.
- [x] `EditorState` sets the param to the key as one complete `Ui`
      gesture (one undo step, bracketed for the host) on the first tick
      the slot reads other than when armed, then ends the learn. A note
      before arming isn't learnt; later notes leave it alone.
- [x] Tests (`examples/widgets/tests/learn.rs`), `design/model.md` (Note
      learn, Built-in bindings), CHANGELOG.

## Close-out (2026-12-07)

Six editor tests over the widgets faceplate (learn, undo and redo, the
same key again, cancel, lamp repaint, tooltip, bad slot) and two
`LastNote` unit tests. The first user is vxn-3's note map.
