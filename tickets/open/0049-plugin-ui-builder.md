---
id: "0049"
title: "PluginUi as a builder that makes the editor"
priority: high
created: 2026-12-16
epic: E003
depends: ["0048"]
---

## Summary

Make `PluginUi` a `const` builder that owns the plugin's identity, and let
it build the editor. New options then don't break plugins, and the CLAP
crate, web host, previews and tests share one way to make an editor.

## Acceptance criteria

- [ ] `PluginUi::new(identity, layout, specs, faceplate, setup)`, usable in
      a `const`, with `factory`, `web_prefix` and the engine snapshot size
      as options. Fields are private, with accessors.
- [ ] `PluginUi::state(link, store)` sets the app version, factory bank and
      store; `editor(link)` and `editor_with(link, store)` add the raster.
      `silkscreen-clap` and `PresetPage` use `state`.
- [ ] With no store, the behaviour matches today's CLAP host: a store in
      memory if there is a factory bank, else no presets.
- [ ] `set_app` and `set_presets` are no longer public.
- [ ] `SilkscreenPlugin::VERSION` is gone, and `NAME` defaults to the
      product name.
- [ ] `cargo silkscreen bundle` fails when the Cargo metadata's `id` or
      `name` differs from the built plugin's, naming both values.
- [ ] The template and examples have no `editor` function of their own.
- [ ] Upgrade notes with before and after; `design/hosts.md` and
      `presets.md` updated.

## Notes

`NAME` stays overridable: a plugin's host name and its preset folder may
already differ, and neither may change once released.

A web page that omits `web_prefix` must fail clearly, since its database
is named from it. Prefer an error at page start that names the option.

If reading the built plugin's descriptor from the tool is costly
(cross-compiled or universal builds), check the native slice only and say
so in `design/building-and-shipping.md`.
