# ProductDesign

How the product works, apart from what it does: its design systems, the design of each of its channels, and later its technical design. It is `design/` at the root, after the folders of the PRD. It is neither a SpecificationItem nor traced; its items are [DesignItems](DesignItem.md), which link the items of the PRD that they serve, and are linked by none of them: the PRD says what the product does whatever its design.

It holds its own design systems, a folder each, `design/ds/<name>/`, as the [Library](LibrarySpecification.md) holds `design-systems/<name>/`, one alone too, each [InteractionDesignSystem](InteractionDesignSystem.md) saying its class in `- type:`; and in a hub it takes design systems of the Library by their names, `- ds: <name>, <name>` after the description of `design/_index.md`. Its channels draw with these, each channel design naming one, see [ChannelDesign](ChannelDesign.md).

## Fields

| Field                                     | Written | Meaning                                                                                                                                                                                                                        |
| ----------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `ds: InteractionDesignSystem*`            | folder  | Its own design systems, a folder each in `design/ds/`, named in lowercase kebab-case, e.g. `design/ds/web/`; listed nowhere, as the folders are the list                                                                     |
| `library_ds: InteractionDesignSystem*`    | bullet  | The design systems of the Library that it takes, `- ds: <name>, <name>` after the description of `design/_index.md`, e.g. `- ds: shop` for `design-systems/shop/`; in a hub only                                        |
| `channels: ChannelDesign*`                | folder  | The design of each channel, a folder per channel in `design/channels/`, flat, named by the ID of the channel, see [ChannelDesign](ChannelDesign.md); `design/channels/_index.md` shows them in the groups of `channels/_index.md`, written by the checker, with the type and the design system of each |

The technical design, such as the database, gets `design/tech/` once a specification needs it.

## Rules

### ProductDesign-BR-1: The PRD links no design

No item outside `design/` links a DesignItem: the design serves the PRD, and the PRD stays as it is whatever its design.

- checked_by: tool
- violation: a step of a use case that links `` [`TableQR/Bill`] ``
- fix: the interaction context lists the step in its `supports`, and the step links nothing of the design

### ProductDesign-BR-2: `ds` names the design systems of the Library that it takes

`- ds:` of `design/_index.md` names design systems of `design-systems/` of the Library of the hub, separated by commas, each once, each named by the design of a channel; and a channel design names a design system of the Library only when `- ds:` lists it, so that what a product takes of the Library is said in one place.

- checked_by: tool
- violation: `- ds: shp`, where the Library has `design-systems/shop/`; `- ds: shop, legacy`, where no channel draws with `legacy`; `- ds: shop` of `design/channels/Kiosk/_index.md`, where `design/_index.md` has no `- ds:`
- fix: `- ds: shop`; `legacy` removed from the list; `- ds: shop` in `design/_index.md`

### ProductDesign-BR-3: The name of a design system is that of no other, and of no channel

A design system of the product is named as none of the Library that the product takes, and as none of its channels, since the qualified ID of a component starts with either, e.g. `web/PrimaryButton` and `TableQR/Frame`; `design/ds/` holds a folder per design system, and nothing else.

- checked_by: tool
- violation: `design/ds/shop/`, and `- ds: shop` in `design/_index.md`; `design/ds/TableQR/`, where `TableQR` is a channel; `design/ds/_index.md`, the files of one design system right in `design/ds/`
- fix: one of them renamed, e.g. `design/ds/web/`; the files moved into `design/ds/<name>/`, which the fix command of the checker does
