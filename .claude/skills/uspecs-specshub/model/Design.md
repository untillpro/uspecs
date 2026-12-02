# Design

How the product works, apart from what it does: the design system of its channels, the design of each, and later its technical design. It is `design/` at the root, after the folders of the PRD. It is neither a SpecificationItem nor traced; its items are [DesignItems](DesignItem.md), which link the items of the PRD that they serve, and are linked by none of them: the PRD says what the product does whatever its design.

## Fields

| Field                         | Written | Meaning                                                                                                                                              |
| ----------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ds: DesignSystem` (optional) | folder  | The design system that the channels share, `design/ds/`: the tokens, the foundations, and the shared components, see [DesignSystem](DesignSystem.md) |
| `channels: ChannelDesign*`    | folder  | The design of each channel, a folder per channel in `design/channels/`, with its own design system, see [ChannelDesign](ChannelDesign.md)            |

The technical design, such as the database, gets `design/tech/` once a specification needs it.
## Rules

### Design-BR-1: The PRD links no design

No item outside `design/` links a DesignItem: the design serves the PRD, and the PRD stays as it is whatever its design.

- checked_by: tool
- violation: a step of a use case that links `` [`TableQR/Bill`] ``
- fix: the interaction context lists the step in its `supports`, and the step links nothing of the design
