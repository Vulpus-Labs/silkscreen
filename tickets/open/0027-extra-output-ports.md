---
id: "0027"
title: "Extra stereo output ports: an engine renders to more than the main pair"
priority: medium
created: 2026-12-07
depends: []
---

## Summary

A plugin declares one stereo output, `main` (`silkscreen-clap`'s audio
ports: one output, and an input if `AUDIO_INPUT`). An instrument whose
parts are mixed elsewhere (a drum machine with a port per drum) needs
more: the main mix plus named stereo ports the host can route.

Let a plugin declare extra stereo output ports by name, and hand the
engine their channels after the main pair's in `Engine::process`, so an
engine that ignores them behaves as now. VST3 comes from the CLAP
build through the wrapper (`design/hosts.md`), which maps CLAP audio
ports to buses; check it does so for the extra ports.

## Acceptance criteria

- [ ] A plugin declares extra output ports (a name each, stereo) at
      compile time, as it declares `AUDIO_INPUT`; none by default.
- [ ] The CLAP build reports them through `audio-ports`, `main` first
      and flagged main; an engine sees their channels after the main
      pair's, zeroed before each block.
- [ ] A host that connects only the main port gets the same output as
      before; a test with the test host covers both cases.
- [ ] The VST3 build shows the extra ports as auxiliary output buses in
      a host (checked in REAPER), or the gap is recorded with the
      wrapper's setting that fixes it.
- [ ] `design/` documents the ports; the guide's plugin page mentions
      them.
