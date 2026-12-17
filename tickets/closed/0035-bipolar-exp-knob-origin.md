---
id: "0035"
title: "BipolarExp knobs fill from the centre"
priority: high
created: 2026-12-16
epic: E003
depends: []
---

## Summary

A knob on a param with `Taper::BipolarExp` fills from the low end, though
the taper's documentation says widgets draw it from the centre.
`ParamKnob::display` compares the taper with `Taper::Bipolar` only.

## Acceptance criteria

- [x] `ParamKnob::display` uses `ParamSpec::is_bipolar`.
- [x] A test covers both bipolar tapers and a linear one.
- [x] No other code in the workspace lists the bipolar tapers for itself.
- [x] CHANGELOG, under Fixed: plugins with such knobs re-bless snapshots.

## Notes

Reproduced on 0.6.0: for a param over -50..50 at 0, `display` gives origin
0.5 with `Bipolar` and 0.0 with `BipolarExp { mid: 20.0 }`.

`ParamFader` gives origin 0.0 for both. Faders draw a cap and not an arc,
so check whether any fader skin reads the origin before deciding that is
right, and record the answer here.

## Faders (answer)

Nothing that draws a fader reads `WidgetState::origin`, so origin 0.0 from
`ParamFader::display` (crates/silkscreen-model/src/binding.rs) is right
for both bipolar tapers and for all others. The only reader of `origin` in
the workspace is `Knob::draw` (crates/silkscreen-core/src/widget.rs,
`state.origin`, the value arc). `Fader` and `SpriteFader` draw a cap
placed by `FaderGeometry::cap(state.value)` and use no other field
(widget.rs, `impl Widget for Fader` and `SpriteFader`); skins supply
sprite frames only. `ParamFader::display` returns `WidgetState::value(..)`
and never sets origin at all. The table's value bar
(crates/silkscreen/src/table.rs) works out its own origin and already
asks `ParamSpec::is_bipolar`.

## Close-out (2026-12-16)

`ParamKnob::display` now asks `ParamSpec::is_bipolar`, and the `Taper`
import there is gone. `knob_fills_from_the_centre_on_both_bipolar_tapers`
in crates/silkscreen-model/tests/knob.rs covers a linear, a `Bipolar` and a
`BipolarExp` param; it fails without the fix (origin 0.0 for `BipolarExp`).
A search of the crates, examples and template found no other list of the
bipolar tapers; the remaining `Taper` matches are the conversions in
param.rs. No snapshot changed. CHANGELOG has the Fixed entry.
