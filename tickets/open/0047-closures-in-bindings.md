---
id: "0047"
title: "Closures wherever a binding takes a function"
priority: medium
created: 2026-12-16
epic: E003
depends: ["0046"]
---

## Summary

`describe_with` and `PanelButton::new` take `fn` pointers, and
`PanelButton::new` a `&'static` slice, while `dimmed_when` and `from_fn`
take closures and any slice. A tooltip for one of many params therefore
can't be written with `describe_with`, and plugins write a wrapper type.

## Acceptance criteria

- [ ] `describe_with` takes `impl Fn(&Model) -> Option<String> + 'static`.
- [ ] `PanelButton::new` takes `&[ParamIndex]` and
      `impl Fn(&Model) -> bool + 'static`.
- [ ] Every public function that takes a predicate or describer in the
      workspace does the same; `SyncedKnob` is checked.
- [ ] A test describes two params through one closure-making function.
- [ ] Upgrade notes cover the changed types.

## Notes

Breaking, because `Described` stops being `Clone`, `Debug` or `Send`
unless its closure is. Adding a second method that takes a closure would
avoid the break and leave a twin, which ADR 0001 argues against.
