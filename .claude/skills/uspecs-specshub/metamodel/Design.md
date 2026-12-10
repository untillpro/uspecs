# Design

How the product works, apart from what it does: the design system of its channels, the design of each, and later its technical design. It is `design/` at the root, after the folders of the PRD. It is neither a SpecificationItem nor traced; its items are [DesignItems](DesignItem.md), which link the items of the PRD that they serve, and are linked by none of them: the PRD says what the product does whatever its design.

## Fields

| Field                         | Written | Meaning                                                                                                                                              |
| ----------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ds: DesignSystem` (optional) | folder, or bullet | The design system that the channels share, the tokens, the foundations, and the shared components, see [DesignSystem](DesignSystem.md): `design/ds/`, or in a workspace one of the [Library](LibrarySpecification.md), `- ds: <name>` after the description of `design/_index.md`, e.g. `- ds: shop` for `design-systems/shop/` |
| `channels: ChannelDesign*`    | folder  | The design of each channel, a folder per channel in `design/channels/`, with its own design system, see [ChannelDesign](ChannelDesign.md)            |

The technical design, such as the database, gets `design/tech/` once a specification needs it.
## Rules

### Design-BR-1: The PRD links no design

No item outside `design/` links a DesignItem: the design serves the PRD, and the PRD stays as it is whatever its design.

- checked_by: tool
- violation: a step of a use case that links `` [`TableQR/Bill`] ``
- fix: the interaction context lists the step in its `supports`, and the step links nothing of the design

### Design-BR-2: It names a design system of the Library once

`- ds: <name>` of `design/_index.md` names a design system of `design-systems/` of the Library of the workspace, the one that every channel of the product draws with; then the product has no `design/ds/`, and no shell names one, as a product has one shared design system, named once.

- checked_by: tool
- violation: `- ds: shp`, where the Library has `design-systems/shop/`; `- ds: shop` in a product that keeps `design/ds/`; `- ds: shop` in `Web/Shell.md`
- fix: `- ds: shop`; `design/ds/` moved into the Library, or the `ds` removed; the `ds` of the shells moved into `design/_index.md`, which the fix command of the checker does
