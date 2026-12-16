# ADR 0001: The structure of the public API

- **Status:** Proposed
- **Date:** 2026-12-16
- **Scope:** How silkscreen's public API is divided: plugin declaration,
  editor set-up, host services, presets, bindings and the engine bridge.
  Epic E003 implements it, in 0.6.1 and 0.7.0.

## Context

Between 0.2.0 (2026-11-23) and 0.6.0 (2026-12-16) silkscreen gained
engine frames, a web transport, note learn, actions, pop-up pages, extra
output ports and Audio Units. Most were added because a plugin needed
them, and each went in where it fitted with the least change. A review of
the API on 2026-12-16, read against the plugins built on it, found the
crate division sound and six structural principles broken inside it.

The parts that hold up, and that this ADR keeps:

- `silkscreen-core` knows nothing of params or engines, and an engine
  depends only on `silkscreen-bridge`.
- Controls are generated and typed, and a build error names the element
  and the fix.
- `EngineSide` gives the CLAP, web and standalone hosts one set of
  audio-thread steps.
- A plugin's CLAP and web crates are small.

Every plugin known to use silkscreen is maintained alongside it, and
each pins a tag. A breaking release costs those plugins one migration at
a time of their choosing.

## The principles, and where the API breaks them

### 1. A type holds state of one lifetime, for one kind of caller

`EditorState` has 67 public methods, 31 of them in its presets module. It holds
four things that differ in who provides them and for how long:

| What | Provided by | Lives |
|---|---|---|
| Widgets, panels, theme, meter sources, random sounds | the plugin | fixed before the first view |
| Preset files, clipboard, name prompt | the host | as long as a window |
| Preset store, app version, licence | whoever assembles the editor | as long as the plugin instance |
| Model, shown pages, undo, telemetry, current preset | the editor | changes as it runs |

All are set through the same kind of `set_*` call on the same object, so
the types don't say which calls a plugin should make, which a host
should, or which must come before a view exists. `set_widget` only takes
effect in views made after it, and nothing enforces that.

**Fix.** One type for each row:

- `EditorSetup`: what the plugin provides, a builder consumed when the
  state is made. Nothing can be set too late, because the builder is gone.
- `HostServices`: preset files, clipboard and prompt, given to the state
  as one value each time a window opens.
- `state.presets()` and `state.presets_mut()`: handles that carry the
  preset methods.
- `EditorState`: the running editor.

### 2. A fact is stated once

- Which `Engine` hook each `EngineEvent` calls is written in
  `silkscreen-bridge`'s `side.rs` and again in `silkscreen-clap`'s
  `processor.rs`.
- A plugin's version is in `PluginUi` and `SilkscreenPlugin`, and its
  name and id in `SilkscreenPlugin` and the Cargo metadata. Only a
  comment says they must match.
- Building an editor from a `PluginUi` (state, app version, presets,
  raster) is written in the CLAP crate, in the web host, and by hand in
  each plugin's `editor(link)` function, including the template's.
- Bipolar tapers are listed in `ParamSpec::is_bipolar` and again in
  `ParamKnob::display`. The second list was not extended when
  `Taper::BipolarExp` was added, so those knobs fill from the wrong end.

**Fix.** The bridge exports its event delivery and the CLAP crate uses
it. `PluginUi` owns the identity, and `PluginUi::editor` builds the
editor for every caller. The knob asks `is_bipolar`.

### 3. Adding an option doesn't break or duplicate what exists

- `PluginUi` is built as a struct literal with public fields, so a new
  field breaks every plugin. Adding `frame` in 0.3.0 did.
- Giving the bridge a frame size produced `bridge_with_frame` beside
  `bridge` and `telemetry_with_frame` beside `telemetry`. The next option
  would double them again.

**Fix.** Options go on builders with defaults. `PluginUi` becomes a
`const` builder, and `bridge` takes a `BridgeConfig`.

### 4. Leaving something out is visible

`Engine` has 12 methods, 10 with default bodies; `Binding` has defaults
too. The defaults suit a plugin's own engine or binding, which should
implement only what it uses. They don't suit a type that wraps another,
where a method left out compiles and drops the call. The licence gate,
which wraps every CLAP plugin's engine, has shipped this fault twice:
`frame` (fixed in 0.3.1) and `action` (fixed in 0.4.1). Every wrapper
binding, in silkscreen and in plugins, carries the same risk.

The CLAP link also remembers the shown page of only eight page groups and
ignores the rest without a message.

**Fix.** A `Wrap` trait forwards every `Binding` method to the wrapped
binding unless it is overridden. The page memory is sized from the
layout. Matches over `EngineEvent` inside silkscreen stay exhaustive, so
adding an event fails to compile wherever it needs handling.

### 5. The library holds what its users would otherwise all write

Plugins repeat, with small differences:

- setting a param as one gesture (`begin`, `set`, `end`);
- the drag, fine-drag, click-to-jump, wheel and reset handling of knobs
  and faders, rewritten to change only what value a position means;
- a binding wrapped to change its tooltip, because `describe_with` takes
  a `fn` pointer and so can't capture which param it describes;
- checking whether telemetry changed since the last draw;
- a gain-reduction bar with a timed release;
- centring a dialog, and opening a list above or below its control;
- in vxn-free's four plugins, 93 lines of CLAP test set-up that differ
  only in the plugin's name.

Repeated gesture code matters most: a missing `end` leaves a host's
automation write open.

**Fix.** Provide each of these once (E003's 0.6.1 tickets).

### 6. One name for one thing, from one import

- The same field is `index` in `EngineEvent` and `param` in `ModelEvent`
  and `HostEvent`.
- A "frame" is a sample frame, a rendered frame of a skin, or the
  engine's snapshot of values.
- The facade re-exports the bindings but not `Edit`, `UiRequest`,
  `ControlEvent` or `WidgetState`, so writing a binding takes imports
  from `silkscreen`, `silkscreen::model` and `silkscreen::core`.

**Fix.** `param` throughout; the engine's frame becomes its *snapshot*;
`silkscreen::prelude` has what a plugin's editor needs.

## Decision

### The layers

```text
PluginUi        const: identity, params, faceplate, factory bank, options
  └─ EditorSetup     the plugin's bindings, widgets, panels, theme
       └─ EditorState     the running editor
            ├─ HostServices     replaced when a window opens
            └─ Presets          handle over the preset session
```

A plugin writes:

```rust
pub const UI: PluginUi = PluginUi::new(
    Identity { vendor: "Example Audio", product: "Tone", version: env!("CARGO_PKG_VERSION") },
    &LAYOUT, &PARAMS, &FACEPLATE, setup,
)
.factory(FACTORY)
.web_prefix("tone");

fn setup() -> EditorSetup {
    EditorSetup::new(controls().into_array())
        .widget(ids::SCOPE, |_| Box::new(MyScope::new()))
        .theme(THEME)
}
```

A host, test or preview calls `UI.editor(link)`, or
`UI.editor_with(link, store)` to keep user presets. Names in this sketch
may change while the tickets are worked; the division may not without
amending this ADR.

### Wrapper bindings

`Wrap` has `inner` and `inner_mut`, plus each `Binding` method with a
forwarding body, and `impl<W: Wrap> Binding for W` makes every wrapper a
binding. A prototype in two crates (2026-12-16) shows that Rust accepts
this alongside direct `Binding` impls in a downstream crate, generic
wrappers, and `Box<dyn Binding>`, which itself becomes a `Wrap`.

It has one cost. Where both traits are imported, calling a shared method
on a concrete wrapper is ambiguous and needs `Binding::describe(&w)`. So
`Wrap` stays out of the prelude; only code that writes a wrapper
imports it.

`Engine` has one wrapper, the licence gate, and a test that every hook
passes through it. It keeps that arrangement unless a second wrapper
appears.

### Two releases

- **0.6.1** has the fixes and the additions, and breaks nothing. Plugins
  can take it at once.
- **0.7.0** has every breaking change together, with upgrade notes, so
  each plugin migrates once. Old forms are removed rather than
  deprecated. Anyone using silkscreen that we don't know of has the
  upgrade notes, and can stay on a 0.6 tag.

## Alternatives considered

- **Leave the structure and fix the defects only.** Cheapest, and 0.6.1
  is close to it. But each new feature would go on adding to
  `EditorState` and breaking `PluginUi`.
- **A new facade crate over the present API.** Plugins could move
  gradually, but there would be two APIs to document and keep in step,
  and the faults would remain in the lower one.
- **Required methods on `Binding` and `Engine`, without defaults.** The
  compiler would catch a missed forward, at the cost of every ordinary
  binding and engine writing out methods it doesn't use, and of every
  new hook breaking every plugin.
- **A macro that generates the forwards.** It would work for both
  traits, but hides the code from readers and tools. The trait needs no
  macro.
- **`#[non_exhaustive]` on `EngineEvent` and `UiRequest`.** It would make
  new variants non-breaking, but would force wildcard arms into
  silkscreen's own crates, which is where principle 4 needs the compiler
  to object.

## Consequences

- Every plugin's `lib.rs` changes at 0.7.0. The change is mechanical and
  mostly removes code.
- Parameter ids, saved state, presets, faceplate element names and the
  behaviour of the wire protocol don't change, so released plugins keep
  their sessions.
- The only intended visual change is to knobs with `BipolarExp`.
- `design/overview.md`, `model.md`, `presets.md`, `hosts.md` and
  `engine-bridge.md` are updated as each ticket lands. They describe how
  silkscreen works; this ADR records why it is divided this way.

## Left alone

- The crate division.
- Parameter table generation, which is ticket 0003.
- Typed names for meter and value slots. Bare indices are a weakness, but
  changing them touches every engine. Reconsider with 0003, which may
  generate them.
- `Editor`'s pass-through methods and public fields, which are dull but
  cause no trouble.
- The word "action", which names a faceplate control kind, a request and
  an engine hook. Renaming the control kind would break every faceplate.
