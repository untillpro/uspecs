# Constraint

A restriction on the choices of design, construction, or project, as arc42, Larman, the RUP, and Wiegers define it: not a behaviour, and verified by a Review. It is abstract, the Constraint of [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing): an [ArchitectureConstraint](ArchitectureConstraint.md) or a [UIUXConstraint](UIUXConstraint.md), both in `constraints/` at the root, a `Grouped<Constraint>`, told apart by the prefix of their IDs, `AC-` and `UX-`; another type, e.g. an organizational constraint, would join them with a prefix of its own.

- extends: [TraceableItem](TraceableItem.md)
