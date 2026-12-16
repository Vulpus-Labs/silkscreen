---
id: E003
title: "A clearer public API: fixes in 0.6.1, new structure in 0.7.0"
status: open
created: 2026-12-16
---

## Goal

Put silkscreen's public API back in order after a month of additions made
one plugin at a time. `adrs/0001-api-structure.md` says which principles
the API breaks and how each is fixed. The work is in two releases: 0.6.1
breaks nothing, and 0.7.0 takes every breaking change at once.

## Tickets

For 0.6.1:

| Ticket | What | ADR principle |
|---|---|---|
| 0035 | `BipolarExp` knobs fill from the centre | 2 |
| 0036 | The CLAP processor uses the bridge's event delivery | 2 |
| 0037 | The CLAP link remembers every page group | 4 |
| 0038 | `Edit::commit`: one change as one gesture | 5 |
| 0039 | Knob and fader dragging, reusable by custom bindings | 5 |
| 0040 | Telemetry change tracking and a gain-reduction bar | 5 |
| 0041 | Stock bindings: pick one position, send an action | 5 |
| 0042 | Placing panels: centred, and beside a control | 5 |
| 0043 | `test_host` runs a block | 5 |
| 0044 | `silkscreen::prelude`, and doc comments on the right methods | 6 |
| 0045 | Release 0.6.1 | |

For 0.7.0:

| Ticket | What | ADR principle |
|---|---|---|
| 0046 | `Wrap`: wrapper bindings forward by default | 4 |
| 0047 | Closures wherever a binding takes a function | 5 |
| 0048 | `EditorSetup`: the plugin's part of the editor | 1 |
| 0049 | `PluginUi` as a builder that makes the editor | 2, 3 |
| 0050 | `HostServices`: the window's part of the editor | 1 |
| 0051 | `Presets`: a handle for the preset methods | 1 |
| 0052 | `BridgeConfig`, and one name for each thing | 3, 6 |
| 0053 | Release 0.7.0 | |

## Dependency order

0035 to 0044 in any order, except 0041 after 0038; then 0045. Work on
0.7.0 starts after 0045, so that `main` can always release a 0.6.x until
then: 0046, then 0047; 0048, then 0049; 0050, 0051 and 0052 in any order;
then 0053.

Plugins migrate under tickets in their own repositories, which depend on
0045 and 0053.

## Acceptance

- The template's `my-synth` crate builds an editor without a hand-written
  `editor` function, and states its name and version once.
- Adding an option to `PluginUi` or the bridge breaks no plugin.
- A wrapper binding contains only the methods it changes.
- At least one real plugin, vxn-3, runs on 0.7.0 with saved sessions and
  presets loading as before.
