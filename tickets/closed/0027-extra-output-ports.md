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

- [x] A plugin declares extra output ports (a name each, stereo) at
      compile time, as it declares `AUDIO_INPUT`; none by default.
- [x] The CLAP build reports them through `audio-ports`, `main` first
      and flagged main; an engine sees their channels after the main
      pair's, zeroed before each block.
- [x] A host that connects only the main port gets the same output as
      before; a test with the test host covers both cases.
- [x] The VST3 build shows the extra ports as auxiliary output buses in
      a host (checked in REAPER), or the gap is recorded with the
      wrapper's setting that fixes it.
- [x] `design/` documents the ports; the guide's plugin page mentions
      them.

## Close-out (2026-12-09)

A plugin names its extra ports in `SilkscreenPlugin::OUTPUT_PORTS`, at
most `MAX_OUTPUT_PORTS` (31). `audio-ports` reports them after `main`,
with ids 1 onward, as stereo and never in place. The engine gets their
channels after the main pair's, zeroed before each block. A port the
host leaves out gets scratch channels allocated at activation, so the
channel count never changes and `process` never allocates.
`examples/tone-plugin/tests/ports.rs` covers the reported ports, every
port connected, and only `main` connected.

vxn-3 (its 0021) declares fourteen ports. REAPER shows its fifteen
outputs (the user). The VST3 build's validator passes, with 15 output
buses. clap-wrapper v0.18 types every output bus `kMain`, with no
setting for `kAux`, as `design/hosts.md` records. The guide doesn't
exist yet (0004, 0005), so `design/hosts.md` is the only document of
the ports.
