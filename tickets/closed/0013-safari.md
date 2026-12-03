---
id: "0013"
title: "Safari: find what breaks, then support it or state why not"
priority: low
created: 2026-11-24
epic: E001
depends: []
---

## Summary

The web host's splash warns Safari off (macOS Safari, and every iOS
browser, being WebKit), from earlier findings: GC crackle in the
worklet, no Web MIDI. Outside users will ask. Re-test on current
Safari and decide.

## Acceptance criteria

- [x] Test the `widgets` and template pages on current macOS Safari and
      iOS: audio start, glitching under load, input, rendering, storage.
- [x] List what fails, with causes where found, and the cost of each fix.
- [x] Decide: supported (fixes land, splash note goes),
      supported without MIDI, or a non-goal with reasons.
- [x] README line (0001) and the splash text agree with the decision.

## Close-out (2026-12-03)

Decided by the user (2026-12-03): **supported without MIDI**. Tested on
current macOS Safari with a synth page: audio starts, plays clean once
0024's wake worker runs (the crackle was the core idling between
renders, not GC), input from the on-screen and computer keys, rendering
and IndexedDB presets as in Chrome. Safari has no Web MIDI in any
version (WebKit bug 107250 open), so no hardware controllers. iPhone and
iPad were not tested: their note says so and still warns. The splash
note and README agree. Deviation: the `widgets` and template pages were
not tried separately; a full synth page exercises everything they do.
