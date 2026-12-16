---
id: "0053"
title: "Release 0.7.0"
priority: medium
created: 2026-12-16
epic: E003
depends: ["0046", "0047", "0048", "0049", "0050", "0051", "0052"]
---

## Summary

Release the new structure of E003, tested on a real plugin before the tag.

## Acceptance criteria

- [ ] vxn-3 is migrated on a branch against this checkout, and its tests
      and snapshots pass. Anything awkward found there is fixed here
      first.
- [ ] A session and a preset saved by vxn-3 on 0.5.2 load unchanged.
- [ ] "Upgrading from 0.6" in the CHANGELOG has before and after code for
      each break (0006).
- [ ] The template builds and its README matches.
- [ ] ADR 0001 is marked Accepted, with any deviation recorded in it.
- [ ] Tagged and pushed, as CLAUDE.md describes.

## Notes

Web pages must take the UI and engine modules from the same tag, as
before.
