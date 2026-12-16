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

- [ ] `cargo semver-checks` passes against v0.6.0 as a patch release.
- [ ] vxn-3 builds and passes its tests against this checkout, through its
      `[patch]` section, before the tag.
- [ ] CHANGELOG lists each addition with the hand-written code it
      replaces.
- [ ] Tagged and pushed, as CLAUDE.md describes.

## Notes

In 0.x cargo treats 0.6.1 as compatible with 0.6.0, so nothing here may
break. If a ticket turns out to need a break, move it to 0.7.0.
