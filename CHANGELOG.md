# Changelog

Changes to silkscreen's crates, which share one version and are released
together as a git tag, `vX.Y.Z`. Before 1.0, a breaking change raises the
minor version (0.2 to 0.3) and anything else the patch version.

The public API is everything the crates export, except items marked
`#[doc(hidden)]` (such as `__private` modules), which exist for macros and
tests and may change in any release. CI runs `cargo semver-checks` against
the latest tag, so a breaking change fails until the version is raised.

## Unreleased

## 0.6.1 (2026-12-17)

Additions and fixes: no plugin needs a code change, though one with
`Taper::BipolarExp` knobs re-blesses its snapshots. Each addition says what
hand-written code it replaces.

### Added

- `Edit::commit(p, plain)` and `Edit::commit_normalized(p, normalized)`
  set a param as one complete gesture, for a click, a wheel step or a menu
  choice. Inside an open gesture on `p` they only set the value.
  silkscreen's own bindings, table, drop-down and preset page use them.
  Replaces: a `begin`, `set`, `end` helper in the plugin (0038).
- `EngineEvent::deliver(engine)` hands an event to the `Engine` hook it
  names. The CLAP processor and `EngineSide::apply_ui` both use it.
  Replaces: a host's own `match` from event to hook (0036).
- `GenerationTracker` remembers the last generation of a telemetry feed a
  widget saw, and `is_new(generation)` says whether there is another.
  Replaces: a `last_generation` field and its comparison in each widget
  (0040).
- `GainReductionBar` is an `EditorWidget` for a compressor's
  gain-reduction bar, read from an engine value, with a range, release
  rate and colour. Replaces: a plugin's own bar widget with its fall
  timing (0040).
- `ParamPick` sets a stepped param to one position on a click and is lit
  while it is there; `return_to` gives a position to go back to when it is
  clicked while lit. Replaces: a `from_fn` binding for each such key
  (0041).
- `ActionButton` sends `UiRequest::Action` on a press, with another value
  under Shift and its own tooltip text. Replaces: a `Binding` written for
  an audition or trigger key (0041).
- `panel::centred(size, window)` and `panel::beside(control, size,
  window)` place a panel of fixed size, and `List::beside(control, width,
  rows, window)` a list shrunk to the whole rows that fit, below the
  control or above it. Replaces: a plugin's own arithmetic for centring a
  dialog or choosing the side a list opens on (0042).
- `silkscreen_clap::test_host` runs audio: `param`, `param_events` and
  `value` for params by CLAP id, `run` and `run_instrument` for one block,
  and `Running` (with `Block`) for several blocks and extra output ports
  without deactivating between them. Replaces: the port, buffer and event
  set-up in a plugin's `tests/common` module (0043).
- `silkscreen::prelude`: the names an editor crate needs to declare params,
  bind controls and write a binding, widget or panel. The template and
  examples use it. Replaces: imports from `silkscreen`, `silkscreen::core`
  and `silkscreen::model` in each file (0044).
- `Travel` holds a knob's or fader's drag, fine drag, click to jump,
  wheel and reset, and tells its binding what to do as a `Move` (`Begin`,
  `Set`, `End`, `Commit`, `Reset`); `hold` keeps a drag at a limit the
  binding stopped at. `ParamKnob`, `ParamFader` and `SyncedKnob` are built
  on it. Replaces: the drag arithmetic copied into a binding that changes
  only what a position means, as a knob that lands on notes (0039).

### Fixed

- The CLAP link remembers the shown page of every page group, not the
  first eight, so an engine made at re-activation is told them all (0037).
- A knob on a `Taper::BipolarExp` param fills its arc from the centre, as
  one on `Taper::Bipolar` does; it filled from the low end. Plugins with
  such knobs re-bless their snapshots (0035).
- A reset, wheel step or preset load that reaches a param while it is
  being dragged no longer closes the drag's gesture. The drag's own end
  then had no gesture to close, which panicked in debug builds, and
  changes after it reached the host outside a gesture (0038).

## 0.6.0 (2026-12-16)

### Added

- `cargo silkscreen bundle --au` (macOS) builds an Audio Unit (AUv2)
  beside the `.clap`, from the clap-wrapper release `--vst3` uses
  (design/building-and-shipping.md, 0034). The plugin's manifest gives
  its identity in `au`, under `[package.metadata.silkscreen.clap]`. With
  `--install`, `--validate` runs Apple's `auval` on it.

### Changed

- `silkscreen_tool::Clap` gains the public field `au`, a breaking change,
  hence 0.6.0. Plugins that don't use `--au` need no change.

## 0.5.2 (2026-12-09)

### Added

- Extra stereo output ports (design/hosts.md, 0027). A plugin names them in
  `SilkscreenPlugin::OUTPUT_PORTS`; there are none by default. The engine
  is handed their channels after the main pair's, zeroed before each
  block, whether or not the host connects them.

## 0.5.1 (2026-12-08)

### Changed

- Pages render cropped to their group's region and a 2-unit margin,
  not as the whole faceplate (design/faceplates.md, 0033): a faceplate
  whose art is a raster no longer embeds it once per page. vxn-3's
  rendered faceplate, 16 pages, embedded about 78 MB of page rasters.

### Added

- `EmbeddedPngs::cropped`, `crop` and `physical`, for PNGs of part of a
  faceplate; `PageGroup::MARGIN` and `PageGroup::crop`, the part a page
  is built with.

## 0.5.0 (2026-12-08)

### Added

- Pop-up page groups (design/faceplates.md): art declared
  `popup.<group>.<n>` opens above the faceplate from the group's tabs,
  and closes on Escape, a press outside it or its tab again.
  `PageGroup` gains `popup`, `PageGroup::popup`, `page_count`, `art`
  and `is_open`; `Layout` gains `popup_at`, `open_popups` and
  `on_popup`. Adding the `popup` field to `PageGroup`, whose fields are
  public, is a breaking change, hence 0.5.0.

## 0.4.1 (2026-12-08)

### Fixed

- CLAP: actions reach the engine. The licence gate, which stands
  between the host and every plugin's engine, didn't forward
  `Engine::action`, so a pad's hit stopped there.

## 0.4.0 (2026-12-08)

### Added

- Actions (design/engine-bridge.md, Actions): a binding asks for
  `UiRequest::Action { id, value }` and the engine receives
  `Engine::action(id, value)` with the UI's other events, before the
  next `process`. A momentary command that isn't a param, as an audition
  pad's hit: never saved, sent to the host or undone, and not a note, so
  a note map and note learn never see it (0030).

### Changed (breaking)

- `EngineEvent` has an `Action` variant and `UiRequest` an `Action`
  variant: a `match` over either needs an arm for it.
- The wire record is version 4 (`codec::VERSION`), with tag 6 for
  `Action`: rebuild a web page's UI and engine modules together.

## 0.3.6 (2026-12-07)

- Note learn: `LearnButton` arms a learn of a note-number param, and the
  next note-on the engine reports in a value slot (`LastNote`) sets it,
  as one undo step (design/model.md, Note learn; 0029).
- An engine may report 32 meters (`ENGINE_METERS`), up from 4: enough
  for a mixer's channel strips, returns and bus (0028). The telemetry
  block grows by 56 words and every offset after the engine peaks
  moves; nothing changes for a plugin, but a web page and its audio
  worklet must come from the same silkscreen, as they already must.

## 0.3.5 (2026-12-04)

- Native, macOS: the mouse cursor shows in plugin windows. baseview
  dropped every cursor when the window became key with the pointer
  already over it; the host now sets it on each pointer event (0026).

## 0.3.4 (2026-12-03)

- Web: Safari is supported, without MIDI controllers (it has no Web
  MIDI). `startAudio` starts `silkscreen-wake.js`, a worker that wakes
  every 5 ms, which stops Safari's worklet crackling at no measurable
  cost; `wakeUrl: null` leaves it out (0013, 0024).
- Web: the CPU meter reads "CPU < 5%" below what a whole-millisecond
  clock can resolve (Chrome's worklet has no `performance.now()`), and
  `onLoad` gets that floor as its second argument (0025).

## 0.3.3 (2026-12-03)

### Added

- `MouseCursor::DiagonalNwSe` and `MouseCursor::DiagonalNeSw`, for a drag
  on both axes at once (design/overlays-and-text.md). The native host maps
  them to baseview's `NwseResize` and `NeswResize`, and the web host to CSS's
  `nwse-resize` and `nesw-resize`.

## 0.3.2 (2026-11-27)

### Added

- The web host supplies a transport (design/engine-bridge.md): `WebEngine`
  gives its engine `Engine::transport` every block, stopped at beat 0 in
  4/4, with a tempo the page sets through `WebEngine::set_tempo`, the
  engine module's new `silkscreen_engine_set_tempo` export, and
  `startAudio`'s `setTempo(bpm)`. Engines whose `transport` hook was never
  called on the web now are, every block. The worklet skips the call for
  engine modules built before this export.
- `mountSynthPage` options (design/hosts.md): `tempo`, a BPM field
  remembered between visits; `links`, a bar of links in the top right;
  and `signup`, a mailing-list form opened from that bar, posted in a new
  tab.

## 0.3.1 (2026-11-25)

### Fixed

- A CLAP plugin's engine frame (`Engine::frame`) now reaches its editor:
  the licence gate that stands between the CLAP processor and every
  engine didn't forward it, so a plugin's frame was never asked for. A
  test now checks that the gate forwards every `Engine` hook.

## 0.3.0 (2026-11-25)

### Added

- Telemetry frames (design/engine-bridge.md): an engine publishes a
  snapshot of many values with `Engine::frame`, once per block, and the
  editor reads the latest complete one with `EditorState::engine_frame`,
  never a torn one. The tap never waits or allocates. A plugin sizes its
  frame with `PluginUi::frame`. Also `bridge_with_frame`,
  `telemetry_with_frame`, `SabLayout::with_frame`,
  `TelemetryTap::write_frame`, `TelemetryReader::poll_frame` and
  `frame`, and `Harness::engine_frame` for tests.

### Changed (breaking)

- `PluginUi` has a `frame` field: add `frame: 0` to a plugin that
  publishes no frame.
- `silkscreen_host_web::connect` and `sab_link` take the frame size:
  pass `PluginUi::frame`.
- `LayoutError` has a `Frame` variant, and the shared buffer's layout is
  version 4: rebuild a web page's UI and engine modules together.

## 0.2.2 (2026-11-24)

### Added

- `cargo silkscreen bundle <package> --vst3` builds a VST3 beside the
  CLAP, from free-audio's clap-wrapper (v0.18.0, which pins VST3 SDK
  3.8.0): the plugin's library linked statically into the wrapper's VST3
  module, so the `.vst3` stands alone. `--sign`, `--notarize` and
  `--install` handle it with the `.clap`; `--validate` builds Steinberg's
  validator and runs it. Needs CMake, git and a C++ compiler.

## 0.2.1 (2026-11-24)

### Fixed

- `silkscreen-clap`'s `test-host` feature now builds on its own: it
  enables the `clack-host` feature of `clack-extensions` that
  `test_host` needs, which before only the workspace's examples did.

### Added

- CI checks every change for semver breaks against the latest release tag.

## 0.2.0 (2026-11-23)

First public release. Crates: `silkscreen`, `silkscreen-core`,
`silkscreen-model`, `silkscreen-text`, `silkscreen-bridge`,
`silkscreen-build`, `silkscreen-clap`, `silkscreen-host-web`,
`silkscreen-host-native`, `silkscreen-cpal`, `silkscreen-harness`,
`silkscreen-tool`.

- SVG faceplates rendered to PNG at build time, with generated layout
  code for their controls.
- Controls, bindings, presets, undo, dialogs and overlays, drawn on the
  CPU.
- A lock-free bridge to the audio engine; engines depend only on
  `silkscreen-bridge`, and can be `no_std`.
- Hosts: CLAP plugins, web pages (the engine in an `AudioWorklet`) and a
  standalone desktop app.
- A pluggable licence check (`CheckCode`); silkscreen ships no licensing
  scheme of its own.
- `cargo silkscreen` to bundle, sign and notarize plugins, and to build,
  serve and deploy web pages.
- A headless test harness with PNG snapshots.
- A getting-started template and the `gain`, `tone` and `widgets`
  examples.
