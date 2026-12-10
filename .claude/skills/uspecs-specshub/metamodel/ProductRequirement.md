# ProductRequirement

A requirement at product level: shared by two or more use cases, applying at none, such as an NFR, a need from an ExternalSystem, or on the architecture or the UI and UX of the product as a whole, see [Requirement-BR-1](Requirement.md#requirement-br-1-where-a-requirement-goes). It is a statement, in `normative/`, and may be refined by other ProductRequirements and by UCRequirements. One on the architecture is in the group Architecture of `normative/README.md`, and one on the UI and UX in the group UI and UX, in the series `R-ARCH` and `R-UX` unless the person asks for others, see [Series](../glossary.md#series); a Review mostly verifies them, by its method, see [Review](Review.md).

- extends: [Requirement](Requirement.md)

## Fields

| Field                | Written | Meaning                                               |
| -------------------- | ------- | ----------------------------------------------------- |
| `channels: Channel*` | bullet  | The channels where it holds; every channel when empty |
