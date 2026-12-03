---
id: "0024"
title: "Web: keep the audio thread's core awake, which stops Safari crackling"
priority: high
created: 2026-12-03
epic: E001
depends: []
---

## Summary

Safari's worklet crackles under light load. It was put down to garbage
collection (0013), but views are already cached and the worklet
allocates nothing per quantum. A worker spinning on `performance.now()`
(an experiment for the load meter, 0025) stopped it; one that only wakes
every 5 ms, doing nothing, stops it too, at no CPU cost that can be
measured. The core the audio thread shares falls into a deep idle
between tiny renders; something waking often keeps it out.

## Acceptance criteria

- [x] `startAudio` starts a worker that sleeps on `Atomics.wait` and
      wakes every 5 ms while the audio runs, and stops it on `close`.
      An option turns it off.
- [x] Safari on a Mac plays without crackling (the user's ear).
- [x] Its cost, measured: within noise of the page without it.
- [x] `design/hosts.md` says why it is there.

## Close-out (2026-12-03)

`js/silkscreen-wake.js`, started by `startAudio` beside the worklet
(`wakeUrl`, null for none) and terminated by `close`. The user played a
synth page in Safari on a Mac with it: clean. Its cost is within noise of
the page without it (headless Chrome, whole-browser CPU over 5 s, three
runs each way: 12–14% of a core either way). A spinning worker fixed it
too but took a core; waking every 1 ms cost 5–20%, every 5 ms nothing
measurable. `design/hosts.md`, "Safari".
