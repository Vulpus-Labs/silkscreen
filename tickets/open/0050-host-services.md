---
id: "0050"
title: "HostServices: the window's part of the editor"
priority: medium
created: 2026-12-16
epic: E003
depends: ["0045"]
---

## Summary

Preset files, the clipboard and the name prompt come from the host and
belong to a window. They are three separate setters on `EditorState`, and
one from a closed window stays until it is replaced. Give them to the
state as one value.

## Acceptance criteria

- [ ] `HostServices`, with `Default` meaning none, and a by-value method
      for each service.
- [ ] `EditorState::set_host_services` replaces all of them at once. The
      three setters are gone; the getters stay.
- [ ] The native window sets them when it opens and clears them when it
      closes. The web host sets them once.
- [ ] A test opens an editor with a clipboard, then one without, and finds
      none in the second.
- [ ] The licence stays outside: it comes from the plugin, through the
      CLAP crate, and lasts as long as the instance.
- [ ] `design/hosts.md` updated.

## Notes

Closing: make sure an export or prompt still in progress when the window
closes can't reach a dead window. The native services hold the window's
context, so check what they do today.
