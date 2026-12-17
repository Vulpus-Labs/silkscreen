---
id: "0034"
title: "cargo silkscreen bundle --au: an Audio Unit from the same wrapper"
priority: medium
created: 2026-12-16
depends: []
---

## Summary

Logic Pro and GarageBand load only Audio Units. clap-wrapper v0.18.0,
which `--vst3` already uses, also builds AUv2, so `--au` can produce a
`.component` from a plugin's CLAP code as `--vst3` produces a `.vst3`.
macOS only; AUv3 is out of scope.

A spike on 2026-12-16 built vxn-3 this way by hand, for arm64. It passed
`auval` and `auval -strict`; see the notes.

## Acceptance criteria

- [x] `cargo silkscreen bundle <package> --au` builds
      `<target>/bundled/<bundle>.component` beside the `.clap`, alone or
      with `--vst3`. On other platforms it fails, saying that Audio
      Units are macOS only.
- [x] `[package.metadata.silkscreen.clap]` takes the manufacturer's name
      and code, the subtype code and the type (`aumu` by default).
      `--au` without a required one, or with a code that isn't four
      ASCII characters, fails before building and names the key. So does
      a manufacturer code with no upper-case letter, since Apple reserves
      those.
- [x] `--universal`, `--sign`, `--notarize` and `--install` apply to the
      `.component` as they do to the `.vst3`. It installs to
      `~/Library/Audio/Plug-Ins/Components`.
- [x] `--validate` with `--au` runs `auval -v <type> <subtype>
      <manufacturer>` and fails if it does. `auval` finds only installed
      components, so this needs `--install`, and the error without it
      says so.
- [x] CI bundles, installs and validates `gain-plugin` as an Audio Unit
      on macOS.
- [x] `design/building-and-shipping.md` and `design/hosts.md` describe
      the Audio Unit build, including that the codes must not change once
      a plugin is public. `CHANGELOG.md` has an entry, and the README's
      licence notes cover Apple's AudioUnitSDK.

## Notes

`vst3.rs` already does most of the work: building the static library,
`lipo`, reading the native libraries and fetching clap-wrapper. Move what
both formats need into a shared module instead of copying it.

The spike's CMake project was the VST3 one with the target replaced:

```cmake
add_library(plugin_au MODULE module.cpp)
target_add_auv2_wrapper(TARGET plugin_au
    OUTPUT_NAME "vxn-3"
    BUNDLE_IDENTIFIER "labs.vulpus.vxn3.au"
    BUNDLE_VERSION "0.1.0"
    MANUFACTURER_NAME "Vulpus Labs"
    MANUFACTURER_CODE "VuLb"
    SUBTYPE_CODE "vxn3"
    INSTRUMENT_TYPE "aumu")
target_compile_definitions(clap-wrapper-shared-detail
    PRIVATE STATICALLY_LINKED_CLAP_ENTRY=1)
target_link_libraries(plugin_au PRIVATE "${RUST_LIB}" ${native})

target_sources(plugin_au-build-helper PRIVATE
    helper_entry.cpp "${CLAP_WRAPPER_DIR}/src/detail/os/macos.mm")
target_link_libraries(plugin_au-build-helper PRIVATE "-framework AppKit")
```

- **The build helper.** `target_add_auv2_wrapper` builds and runs an
  executable that writes the `Info.plist` and the entry points. It links
  `clap-wrapper-shared-detail`, so with `STATICALLY_LINKED_CLAP_ENTRY`
  set it fails to link, for want of `clap_entry` and
  `os::getPluginPath()`. The last two commands fix that. Given its
  configuration from CMake, the helper never loads the plugin, so
  `helper_entry.cpp` only needs a stub:

  ```cpp
  #include <clap/clap.h>
  extern "C" const clap_plugin_entry_t clap_entry = {
      CLAP_VERSION, nullptr, nullptr, nullptr};
  ```

- **SDK.** clap-wrapper fetches Apple's AudioUnitSDK 1.1.0 itself. Check
  its licence at that tag for the README.
- **Extra output ports (0027)** arrive as separate, named output buses:
  all 16 of vxn-3's did, and each voice tried sounded on its own.
- **Not tried in the spike:** a universal build, Developer ID signing,
  notarization, resizing the editor, its mouse and keyboard input, or any
  DAW. vxn-3's 0076 covers the checks in hosts.

## Progress (2026-12-16)

- The tool's new `au` module, and `wrapper`, which holds what it shares
  with `vst3`. The identity is an `au` table inside
  `[package.metadata.silkscreen.clap]`. Codes must be four ASCII letters
  or digits, stricter than the criterion, so that they are safe in the
  `Info.plist` and the generated CMake.
- The tool writes the manufacturer's and plugin's names into the finished
  `Info.plist`: the wrapper would show the bundle's file name, and doesn't
  escape what it writes.
- On an arm64 Mac: `gain-plugin` (`aufx`, universal) and `tone-plugin`
  (`aumu`) pass `auval`, and `tone-plugin`'s VST3 still passes Steinberg's
  validator (47 of 47). `auval` warns that an `aufx` implements MIDI
  input; the wrapper's components all do.
- `--sign` checked with an ad-hoc identity only.
- `Clap` is a public struct, so its new `au` field is a breaking change:
  every crate is now at 0.6.0.
- CI run 49924948930: `gain-plugin` bundled, installed and passed by
  `auval` on macOS 15. Released in 0.6.0.

## Close-out (2026-12-17)

`--au` landed in 0.6.0, as the criteria describe, with codes limited to
letters and digits. vxn-3's release workflow (its run 49936679065) built
a universal `.component`, signed it with a Developer ID and had it
notarized and stapled; Gatekeeper accepts it and `auval` passes the
installed copy. Behaviour in hosts is checked under vxn-3's 0076.
