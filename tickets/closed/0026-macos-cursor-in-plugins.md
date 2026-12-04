---
id: "0026"
title: Show the mouse cursor in macOS plugin windows
priority: high
created: 2026-12-04
epic: none
depends: []
---

## Summary

In a CLAP on macOS the cursor never changes: every `MouseCursor` an
editor asks for stays an arrow, though the web host shows them. baseview
applies a cursor only while it believes the pointer is inside the view,
which it learns from `mouseEntered:`; AppKit sends that only when the
pointer crosses into the view while its window is key (its tracking area
is `ActiveInKeyWindow`). A plugin window that becomes key with the pointer
already over it, as when it is opened and then clicked, never hears it.

## Acceptance criteria

- [x] On macOS the native host sets the `NSCursor` itself on each pointer
      move, press and release the view receives, as well as telling
      baseview of each change.
- [x] The mapping lives in one place (`cursor.rs`), baseview's and
      AppKit's side by side.
- [x] Checked by eye in a DAW: hand, grabbing, the resize cursors and the
      diagonals show over Curvaceous's handles and halos.
- [x] CHANGELOG under Unreleased.

## Notes

Setting the cursor on every event, not only on a change, also restores it
if the DAW's window sets another. If hover cursors still fail while the
plugin window is not key, the view receives no `mouseMoved:` then either;
the fix would be a tracking area of our own with `ActiveAlways`.

Setting it once was not enough: the cursor showed, then flickered back to
the arrow. baseview's `mouseMoved:` hands the event to us, then to its
superclass, which passes it up to the DAW's window, which sets its own
cursor. The host now also sets the cursor once more on the next turn of
the run loop (`performSelector:withObject:afterDelay:inModes:`, common
modes), after the event has gone up the chain.

## Close-out (2026-12-04)

Checked in Reaper with Curvaceous: the cursors show and stay. The
deferred second set was needed; setting once on each event flickered.
