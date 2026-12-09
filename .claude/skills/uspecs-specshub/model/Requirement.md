# Requirement

A "shall" statement, narrower than Wiegers' usage, functional or non-functional: what the product does or is, its architecture and its UI and UX included, as Wiegers, the RUP, Larman, and arc42 count a constraint among the requirements. It is abstract: every Requirement is a [ProductRequirement](ProductRequirement.md) or a [UCRequirement](UCRequirement.md). It is Normative: it applies at the behaviours that meet it, and is verified by VerificationCases.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                                                            |
| ------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional)       | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere                                                                                                                  |
| `applies_when: Condition+` (optional) | bullet  | The settings where it holds, conditions on fields that all hold, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-scoped-by-a-setting); none means whatever the settings |

## Rules

### Requirement-BR-1: Where a requirement goes

A requirement that only one use case needs belongs to that use case: it is the text of a step when the step fully states it, otherwise a UCRequirement. A ProductRequirement is shared by two or more use cases, applies at none, such as an NFR, is what the product needs from an ExternalSystem, or is on the architecture or on the UI and UX of the product as a whole, though one use case needs it, as a BusinessRule is placed by what it is about.

- checked_by: agent
- violation: a ProductRequirement that applies at one use case only, is not a need from an ExternalSystem, and is not on the architecture or the UI and UX of the product as a whole
- fix: the text of the step that states it, or a UCRequirement of that use case

### Requirement-BR-2: Its reference to the source

A requirement taken from another document keeps its reference: the ExternalSpec is an upstream of the UCRequirement, or of the use case whose step states the requirement, with the ID in that document as `part`.

- checked_by: agent
- violation: a step that states R-QR-9 of PRD 1.0, and a use case without the upstream PRD
- fix: `- [PRD]` with `- part: R-QR-9` in the upstreams of the use case

### Requirement-BR-3: Imposed or needed, not chosen

A requirement states what an Origin imposes or what the product needs, never a choice of design of the team, which is an ADR.

- checked_by: agent
- violation: "R-ARCH-3: The backend is written in Go", a choice of the team
- fix: an ADR of the team, outside the specification

### Requirement-BR-4: Stated as a need

A requirement states what the product does or is. It is worded as a restriction, with "only", "no", "never", or "not", only when its source states the restriction.

- checked_by: agent
- violation: "Android only", where the PRD says that the kiosk runs on Android
- fix: "The kiosk runs on Android"
