---
id: "0045"
title: "Release 0.6.1"
priority: medium
created: 2026-12-16
epic: E003
depends: ["0035", "0036", "0037", "0038", "0039", "0040", "0041", "0042", "0043", "0044"]
---

## Summary

Release the fixes and additions of E003.

## Acceptance criteria

- [x] `cargo semver-checks` passes against v0.6.0 as a patch release.
- [x] vxn-3 builds and passes its tests against this checkout, through its
      `[patch]` section, before the tag.
- [x] CHANGELOG lists each addition with the hand-written code it
      replaces.
- [x] Tagged and pushed, as CLAUDE.md describes.

## Notes

In 0.x cargo treats 0.6.1 as compatible with 0.6.0, so nothing here may
break. If a ticket turns out to need a break, move it to 0.7.0.

## Close-out (2026-12-17)

Released as `v0.6.1`: every crate is at 0.6.1 and the changelog is dated.
`cargo semver-checks` finds no breaking change since v0.6.0. Before the
tag, vxn-3 (at `0c22e00`) passed its tests, with no snapshot changed, and
its lints on this tree, and its CLAP and VST3 bundle passed Steinberg's
validator.

Uncommenting vxn-3's `[patch]` isn't enough for that when the version has
been raised: its `Cargo.lock` keeps the tagged release, with a warning
that the patch was not used, until `cargo update` is run on the
silkscreen crates.
