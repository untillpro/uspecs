# Constraint

A grouping of the constraints of the product by topic, e.g. those of the payment. A constraint is a restriction on the choices of design, construction, or project, as arc42, Larman, the RUP, and Wiegers define it: not a behaviour, and verified by a Review. It is the Constraint of [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing), and it holds two types, the [ArchitectureConstraints](ArchitectureConstraint.md) and the [UIUXConstraints](UIUXConstraint.md); another type, e.g. an organizational constraint, would join them with a prefix of its own.

It is `constraints/` at the root, its items told apart by the prefix of their IDs, `AC-` and `UX-`; it can hold other Constraints, its topics, see [BR-25](../rules/BR-25.md), and it is neither a SpecificationItem nor traced.

## Fields

| Field                                   | Written | Meaning                                        |
| --------------------------------------- | ------- | ---------------------------------------------- |
| `architecture: ArchitectureConstraint*` | folder  | The constraints on its architecture, `AC-1.md` |
| `ui_ux: UIUXConstraint*`                | folder  | The constraints on its screens, `UX-1.md`      |
| `constraints: Constraint*`              | folder  | The topics below it                            |
