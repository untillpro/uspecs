# Requirement

A "shall" statement, narrower than Wiegers' usage, functional or non-functional. It is abstract: every Requirement is a [ProductRequirement](ProductRequirement.md) or a [UCRequirement](UCRequirement.md). It is Normative: it applies at the behaviours that meet it, and is verified by VerificationCases.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                           | Written | Meaning                                                                           |
| ------------------------------- | ------- | --------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional) | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere |

## Rules

### Requirement-BR-1: Where a requirement goes

A requirement that only one use case needs belongs to that use case: it is the text of a step when the step fully states it, otherwise a UCRequirement. A ProductRequirement is shared by two or more use cases, applies at none, such as an NFR, or is what the product needs from an ExternalSystem.

- checked_by: agent
- violation: a ProductRequirement that applies at one use case only, and is not a need from an ExternalSystem
- fix: the text of the step that states it, or a UCRequirement of that use case

### Requirement-BR-2: Its reference to the source

A requirement taken from another document keeps its reference: the ExternalSpec is an upstream of the UCRequirement, or of the use case whose step states the requirement, with the ID in that document as `part`.

- checked_by: agent
- violation: a step that states R-QR-9 of PRD 1.0, and a use case without the upstream PRD
- fix: `- [PRD]` with `- part: R-QR-9` in the upstreams of the use case
