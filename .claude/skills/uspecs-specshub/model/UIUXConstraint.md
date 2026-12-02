# UIUXConstraint

A constraint on how the user interface looks or behaves that no step of a use case states, e.g. "The QR app does not reuse the full-screen linear flow of the kiosk", or "One fixed design that each venue brands". It is a statement, sourced by an Origin, and verified by a Review.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                           | Written | Meaning                                                                           |
| ------------------------------- | ------- | --------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional) | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere |
| `channels: Channel*`            | bullet  | The channels where it holds; every channel when empty                             |

## Rules

### UIUXConstraint-BR-1: Not measurable

A UIUXConstraint is not measurable; what can be measured, such as a contrast ratio or WCAG 2.1 AA, is a ProductRequirement verified by an NFR Scenario.

- checked_by: agent
- violation: a UIUXConstraint "Text has a contrast ratio of at least 4.5:1"
- fix: a ProductRequirement, verified by an NFR Scenario
