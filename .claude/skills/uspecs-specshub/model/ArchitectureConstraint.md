# ArchitectureConstraint

A constraint on the architecture of the product, imposed by an Origin, e.g. "Payments go through one payment provider only". It is a statement, verified by a Review.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                           | Written | Meaning                                                                           |
| ------------------------------- | ------- | --------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional) | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere |

## Rules

### ArchitectureConstraint-BR-1: Imposed by an Origin

An ArchitectureConstraint is imposed by an Origin, its upstream; a choice of the team is an ADR, not an ArchitectureConstraint.

- checked_by: agent
- violation: "The backend is written in Go", a choice of the team
- fix: an ADR of the team, outside the specification
