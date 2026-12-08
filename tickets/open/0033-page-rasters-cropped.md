---
id: "0033"
title: "Page rasters cropped to their group's region"
priority: high
created: 2026-12-08
epic: none
depends: []
---

## Summary

The build renders each page as the whole faceplate (`page_svgs`, then
`render` at `analysis.size`, `lib.rs`), and the compositor crops the
shown page to its group's region at run time (`compositor.rs`,
`regions`). With flat vector art that costs little: outside the region
a page is the base faceplate, flat colour that PNG compresses to almost
nothing. With a raster behind the art it costs the whole faceplate per
page.

vxn-3 found it (its ticket 0048). Its faceplate is now a Blender render
linked with `<image href>`, and it has 16 pages (14 voice pages and 2
effects pages). Each page's PNG is 2240×1280 at 2× and 2.66 MB, though
its region is 580×476. The plugin grew from 6 MB to 83 MB, about 78 MB
of it page rasters, three scales each.

Render each page cropped to its group's region, at each scale, and
embed only that. The compositor draws the cropped raster at the
region's origin. Cropped, vxn-3's pages should come to about a tenth
of what they are now: a plugin of about 20 MB.

## Acceptance criteria

- [ ] Each page's PNG, at each scale, is its group's region in physical
      pixels, rounded the way the compositor rounds the region now
      (`Rect::to_physical`, then intersected with the frame), so the
      crop lines up pixel for pixel.
- [ ] The compositor draws a page from its cropped raster. A page shown
      at 1×, 1.5× and 2× matches the current full-faceplate crop
      pixel for pixel; `examples/widgets`' page snapshots don't change.
- [ ] A zoom that wasn't pre-rendered (resampled from the nearest
      scale) still lines up with the base faceplate at the region's
      edges.
- [ ] Pages that match still share one raster.
- [ ] Pop-up pages (0032) still work, their page 0 closed with no art.
- [ ] `design/faceplates.md` says pages render cropped to their region.
- [ ] A test with a raster-backed faceplate (a noisy `<image>` under two
      pages) checks that each page's embedded PNG is the region's size.

## Notes

- `PageGroupCode` already carries `region`; the generated code may
  need each scale's physical crop as well, if rounding at run time
  could differ from the build's.
- Fetch mode (`fetch(prefix)`) names page PNGs by URL; the crop changes
  their size, not their names.
- The render cache key (`key.at(analysis.size, scale)`) should then
  cover the region, so moving a page's art re-renders it.
