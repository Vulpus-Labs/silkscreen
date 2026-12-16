---
id: "0046"
title: "Wrap: wrapper bindings forward by default"
priority: high
created: 2026-12-16
epic: E003
depends: ["0045"]
---

## Summary

A binding that wraps another must forward every `Binding` method by hand,
and one it forgets is silently replaced by the default. Add the `Wrap`
trait of ADR 0001: every method forwards unless overridden.

## Acceptance criteria

- [ ] `Wrap`, with `inner`, `inner_mut` and a forwarding body for each
      `Binding` method, and `impl<W: Wrap> Binding for W`.
- [ ] `Box<B>`, `Dimmed`, `Described` and the `gain-standalone` example's
      `DropLogger` use it.
- [ ] A test wraps a binding that answers every method distinctly, and
      checks that each answer comes through an empty wrapper.
- [ ] `Wrap`'s docs say that new `Binding` methods must be added to it,
      and why it isn't in the prelude.
- [ ] `design/model.md` describes wrappers.

## Notes

The prototype is described in ADR 0001, with its one cost: a shared method
called on a concrete wrapper is ambiguous where both traits are imported.

The compiler doesn't catch a method added to `Binding` and left out of
`Wrap`, which is why the test must cover every method. That is one place
to check in place of one per wrapper.
