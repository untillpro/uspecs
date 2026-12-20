# ChannelDesign

The design of one channel of the product: how a person or another system reaches the product through it, whatever its medium, a screen, an API, or a command line. It is a folder of `design/channels/`, named by the ID of its [Channel](Channel.md), e.g. `design/channels/TableQR/`, its `_index.md` saying its class in `- type:`, a concrete class of the MetaModel that extends ChannelDesign, e.g. `UIChannelDesign` ([BR-24](../rules/BR-24.md)); a channel whose class of design the MetaModel has not yet, such as an API, has no folder. It is abstract, and neither a SpecificationItem nor traced; its items are.

It names the one design system it draws with, of the product or of the [Library](LibrarySpecification.md) that the product takes, see [ProductDesign](ProductDesign.md), of a class that fits it; and it may extend it in a folder of its own, `ds/`, its extension: more components, which no other channel draws, and the frame of a UI channel, of the class of the design system it extends, with no `type` and no tokens of its own. The class of its interaction contexts is the one that the class of its design system supports, e.g. an [HTMLInteractionContext](HTMLInteractionContext.md) in a channel that draws with an [HTMLDesignSystem](HTMLDesignSystem.md); it is never written.

## Fields

| Field                                   | Written | Meaning                                                                                                                                                                                         |
| --------------------------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `type`                                  | bullet  | Its class, the name of a concrete class of the MetaModel that extends ChannelDesign, e.g. `- type: UIChannelDesign`                                                                            |
| `ds: InteractionDesignSystem`           | bullet  | The design system it draws with, by its name, one of the product, `design/ds/<name>/`, or one of the Library that `- ds:` of `design/_index.md` lists, e.g. `- ds: web`                       |
| `start: Start*`                         | bullet  | Where the channel starts: a sub-bullet per interaction context, its link, then `, when` and the condition, e.g. ``[`TableQR/Menu`], when the guest scans the code of a table``; one alone may have no condition; none while the place where the channel starts is not designed yet, which its description then names |
| `extension: InteractionDesignSystem` (optional) | folder | `ds/`, the extension of its design system: the components of the channel, and the frame of a UI channel, see [InteractionDesignSystem](InteractionDesignSystem.md)                     |
| `ic: Grouped<InteractionContext>`       | folder  | `ic/`, a [Grouped](Grouped.md), the places of the channel, a file each, named by its ID, e.g. `ic/Bill.md`                                                                                      |

Its `_index.md` holds its title, the ID of the channel, the sentence of what the channel is and how it shows, its fields, and `## Contents`, which the checker writes.

## Rules

### ChannelDesign-BR-1: Its folder is named by the ID of its channel

The folder of a channel design is named by the ID of a Channel of the product.

- checked_by: tool
- violation: `design/channels/QR/`, where the channel is `TableQR`
- fix: `design/channels/TableQR/`

### ChannelDesign-BR-2: `ds` names one design system that fits it

`ds` names one design system, of the product or of the Library that the product takes, whose class extends the class of `ds` of the class of the channel design, e.g. a [UIDesignSystem](UIDesignSystem.md) for a [UIChannelDesign](UIChannelDesign.md).

- checked_by: tool
- violation: no `- ds:`; `- ds: web, kiosk`; `- ds: payments-api`, a design system of `- type: APIDesignSystem`, in a channel design of `- type: UIChannelDesign`
- fix: `- ds: web`; one design system, and the components of the other moved into the extension of the channel; a UI design system

### ChannelDesign-BR-3: It says where its channel starts, in `start` or in its description

`start`, when it is written, has a sub-bullet per interaction context of its channel where the channel starts: its link, then `, when` and the condition; only a start that is the one of its channel may have no condition. A channel design with no `start` names in its description where its channel starts.

- checked_by: tool
- violation: `- start: [`TableQR/Menu`]` with a second start under it; a start in another channel
- fix: `- start:` with `` - [`TableQR/Menu`], when the guest scans the code of a table `` under it

### ChannelDesign-BR-4: Its extension extends one design system

`ds/` of a channel design extends the design system that the channel names, and is of its class: it has no `type`, no tokens, and no themes or layouts of its own, which are of the design system it extends.

- checked_by: tool
- violation: `- type: HTMLDesignSystem` in `design/channels/TableQR/ds/_index.md`; `tokens.resolver.json` in `design/channels/TableQR/ds/`
- fix: no `type`; the tokens in the design system that the channel names, a profile per channel that draws with it
