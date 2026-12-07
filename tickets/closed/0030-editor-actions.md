---
id: "0030"
title: "Actions: a binding sends the engine a momentary command"
priority: medium
created: 2026-12-07
epic: none
depends: []
---

## Summary

A drum machine's pads audition their voices from the editor. The
editor reaches the engine only through param values, the shown page and
patch-load marks; notes come from the host alone. A hidden param would
reach the host as automation and be saved with the patch, and a note
would play every voice the note map gives that key and be caught by
note learn.

An action is a pair, `id` and `value`, whose meaning the engine
decides. A binding asks for one with `UiRequest::Action`; the editor
puts it on the ring with the values around it, in order; hosts hand it
to `Engine::action`. It never reaches the host, the model's history or
`Engine::note`.

Breaking: new variants in `EngineEvent` and `UiRequest` (both
exhaustive), and the wire record's version.

## Acceptance criteria

- [x] `EngineEvent::Action { id: u16, value: f32 }`; codec tag 6,
      `VERSION` 4, round-tripped.
- [x] `Engine::action`, a no-op by default; delivered by `EngineSide`
      (standalone, web) and the CLAP processor, never as output events.
- [x] `UiRequest::Action`, sent on the link by the editor.
- [x] Test: a binding's action reaches the engine in order, with the
      modifiers it read, and leaves nothing to undo.
- [x] `design/engine-bridge.md` (Actions), `design/model.md`
      (Requests to the view), CHANGELOG; version 0.4.0.

## Close-out (2026-12-07)

`EngineEvent::Action`, `Engine::action`, `UiRequest::Action`; delivered
by `EngineSide` and the CLAP processor, to the engine only. Test
`an_action_reaches_the_engine_and_changes_nothing`
(silkscreen-harness, editor). The crates are at 0.4.0, unreleased:
vxn-3's audition pads are the first user.
