# InteractionContext

A place in a channel where a person or another system does a set of related tasks, e.g. the bill of a table, which the guest reads and pays from; the term comes from usage-centered design. It is a file in `ic/` of the design of its channel, named by its ID, e.g. `design/channels/TableQR/ic/Bill.md`, linked as `` [`TableQR/Bill`] ``, and belongs to that channel alone. It links the steps of the use cases that are done in it, and restates none of them. It is abstract: its class is the one that the class of the design system of its channel supports, e.g. an [HTMLInteractionContext](HTMLInteractionContext.md) in a channel that draws with an [HTMLDesignSystem](HTMLDesignSystem.md), never written, see [ChannelDesign](ChannelDesign.md).

Its name is always in full, an interaction context, never a context, which is a bounded context of the product, see [Context](Context.md).

- extends: [DesignItem](DesignItem.md)

## Fields

| Field                               | Written | Meaning                                                                                                                                                                           |
| ----------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `supports: ActionStep*`             | bullet  | The steps of use cases done in it, linked by their IDs, e.g. `[UC-TAB-2-1], [UC-TAB-2-2]`; the link "supported by" of [Tracing](TraceableItem.md#tracing) |
| `leads_to: InteractionContext*`     | bullet  | The interaction contexts of its channel that a person goes to from it, which the navigation map of the channel draws                                                            |

## Rules

### InteractionContext-BR-1: It supports only steps of use cases of its channel

It supports only ActionSteps of use cases whose `channels` hold its channel.

- checked_by: tool
- violation: `- supports: [UC-12-3]` in `TableQR/ic/Bill.md`, where UC-12 runs on the `Kiosk` only
- fix: the step in an interaction context of the `Kiosk`, or the channel in the `channels` of UC-12

### InteractionContext-BR-2: It leads within its channel

`leads_to` names interaction contexts of its own channel, and not itself.

- checked_by: tool
- violation: `- leads_to: [`Kiosk/Menu`]` in `TableQR/ic/Bill.md`
- fix: an interaction context of `TableQR`

### InteractionContext-BR-3: It is called an interaction context, never a context

An interaction context is named in full, never a context, which names a bounded Context of the product.

- checked_by: agent
- violation: "the bill context of the QR app"
- fix: "the interaction context Bill of the QR app"
