---
id: "0032"
title: "Pop-up page groups: a page drawn above the faceplate"
priority: medium
created: 2026-12-08
epic: none
depends: []
---

## Summary

A page group shows its pages inline: the region always shows one page,
and the controls under it belong to the pages. vxn-3 (its ticket 0039)
wants a voice's settings to open as a pop-up from that voice's mixer
strip, above the mixer, and close again. A `Panel` can't do it: panels
draw themselves, so they can't carry faceplate art or bound controls.

A pop-up page group is a page group whose page 0 is "closed": it has no
art and shows nothing. Pages 1 to n are drawn above every control that
isn't on one of its pages, with their own controls on top. While one is
open, controls under its region take no input. A click outside it
closes it, as does Escape and a second click on its own tab.

## Acceptance criteria

- [x] `popup.<group>.<n>` art outside the controls layer, `n` from 1,
      declares a pop-up group; its tabs are `tab.<group>.<n>` and its
      controls sit in `<g data-page="<group>.<n>">` as for any page.
      Tabs and art are exactly `1..=n`, or the build fails naming the
      group and the missing page. A group can't have both `page.` and
      `popup.` art.
- [x] `PageGroup::popup` marks one; `PageGroup::page_count` counts the
      closed page; `PageGroup::art(page)` is `None` for page 0.
- [x] The compositor draws the base, inline groups' pages and every
      control not on a pop-up page, then each open pop-up's art and its
      controls. Closing repaints what it covered.
- [x] Hit-testing inside an open pop-up's region finds only that page's
      controls. A base control wholly under an open pop-up isn't
      repainted when its widget changes.
- [x] In the editor, a press outside an open pop-up closes it and goes
      no further, unless it is on one of the group's tabs, which shows
      that tab's page. A press on the open page's tab closes it. Escape
      closes the topmost open pop-up.
- [x] `examples/widgets` gains a pop-up page with snapshots: closed,
      open, and closed again.
- [x] `design/faceplates.md` describes pop-up groups; CHANGELOG entry.

## Close-out (2026-12-08)

Landed as planned. A pop-up's tabs start at 1, and the build refuses a
tab 0 by name rather than as a gap. There is no close button: a press
outside, Escape and the open page's tab cover it, and a page can draw
its own hint. Pop-ups aren't saved as UI state, so an editor always
opens with them closed. `PageGroup` gaining a public field is a
breaking change, so the release carrying this is 0.5.0.
