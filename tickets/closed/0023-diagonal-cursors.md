---
id: "0023"
title: Diagonal drag cursors
priority: medium
created: 2026-12-03
epic: none
depends: []
---

## Summary

A canvas binding whose drag moves both axes at once, such as the corner
of a box sized in x and y, has no cursor that says so. `Hand` says
something can be taken, not which way it moves. Add the two diagonal
resize cursors.

## Acceptance criteria

- [x] `MouseCursor::DiagonalNwSe` and `MouseCursor::DiagonalNeSw`.
- [x] The native host maps them to baseview's `NwseResize` and
      `NeswResize` (all three platforms have them). The web host maps
      them to CSS's `nwse-resize` and `nesw-resize`.
- [x] design/overlays-and-text.md lists them; CHANGELOG under Unreleased.

## Close-out (2026-12-03)

The enum is `#[non_exhaustive]`, so adding variants is not a breaking
change: the next release is a patch.
