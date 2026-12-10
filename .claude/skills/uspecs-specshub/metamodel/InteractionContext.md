# InteractionContext

A place in a channel of kind `ui` where a person does a set of related tasks, e.g. the bill of a table, which the guest reads and pays from; the term comes from usage-centered design. It is a file in `ic/` of its channel, named by its ID, e.g. `design/channels/TableQR/ic/Bill.md`, linked as `` [`TableQR/Bill`] ``, and belongs to that channel alone. It links the steps of the use cases that a person does in it, and the fields of the model that it shows, and restates none of them; its drawing puts together the components of the design system of its channel and of the shared one, with example content, and its parts say what each does there.

Its name is always in full, an interaction context, never a context, which is a bounded context of the product, see [Context](Context.md).

- extends: [DesignItem](DesignItem.md)

## Fields

| Field                               | Written | Meaning                                                                                                                                                                           |
| ----------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `supports: ActionStep*`             | bullet  | The steps of use cases done in it, linked by their IDs, e.g. `[UC-TAB-2-1], [UC-TAB-2-2]`; the link "supported by" of [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing) |
| `leads_to: InteractionContext*`     | bullet  | The interaction contexts of its channel that a person goes to from it, which the navigation map of the channel draws                                                            |
| `drawing`                           | section | `## Drawing`: one `html` block of the custom elements of the design systems of its channel, with example content, the component of the shell around it; or, for a place that shows otherwise in some situations, a named drawing for each, two or more, a `###` with its name, e.g. `### At a table`, and its `html` block, the first the one its page opens at |
| `parts: Part+`                      | section | `## Parts`: a bullet per component that its drawings use, any of them, but the shell's, see [Part](Part.md)                                                                      |

The drawing is HTML of components only, and the interaction context has no script of its own: a behaviour is in a component, written once in the design system, and the moves between interaction contexts are their links, `leads_to`. A named drawing shows the place in a situation in which it shows otherwise, e.g. an order at a table and one in direct sales, or a list filtered and one not; it is drawn with the attributes of its components, and its page switches between the drawings as it does between the themes and the layouts, see [Shell](Shell.md); the parts are one list for all of them. Its drawings show the text of the product as the product shows it, its labels and its messages, which the rules of the writing of the specification do not reach, such as its punctuation and the case of its labels; the example content is made up, the names and the amounts that a person would see.

## Rules

### InteractionContext-BR-1: Steps of its channel

It supports only ActionSteps of use cases whose `channels` hold its channel.

- checked_by: tool
- violation: `- supports: [UC-12-3]` in `TableQR/ic/Bill.md`, where UC-12 runs on the `Kiosk` only
- fix: the step in an interaction context of the `Kiosk`, or the channel in the `channels` of UC-12

### InteractionContext-BR-2: It leads within its channel

`leads_to` names interaction contexts of its own channel, and not itself.

- checked_by: tool
- violation: `- leads_to: [`Kiosk/Menu`]` in `TableQR/ic/Bill.md`
- fix: an interaction context of `TableQR`

### InteractionContext-BR-3: A drawing of components

Each custom element of its drawings, a tag with a `-`, is the tag of a DesignComponent of the design system of its channel, or of the shared one; and none takes `title`, a global attribute of HTML that the browser shows as a tooltip over all of the element, which hides the tip of each part inside it on its page.

- checked_by: tool
- violation: `<tqr-tip-chooser>`, and no component with that tag; `<kiosk-cart>` of the design system of the Kiosk; `<tqr-frame title="Table 12">`
- fix: a component `TipChooser` with `- tag: tqr-tip-chooser` in `TableQR/ds/components/`; a component of the design system of the QR app, or of the shared one; `<tqr-frame heading="Table 12">`, the attribute named otherwise

### InteractionContext-BR-4: A part for each component

`## Parts` holds a Part for each component that its drawings use, any of them, but the component of its shell, each once, and none for a component that no drawing uses.

- checked_by: tool
- violation: `<tqr-bill-lines>` in the drawing, and no part `` [`TableQR/BillLines`] ``
- fix: `` - [`TableQR/BillLines`]: the lines of the bill; shows [`BillLine`].(article, quantity, price) ``

### InteractionContext-BR-5: Named in full

An interaction context is named in full, never a context, which names a bounded Context of the product.

- checked_by: agent
- violation: "the bill context of the QR app"
- fix: "the interaction context Bill of the QR app"

### InteractionContext-BR-6: One drawing, or several named ones

`## Drawing` holds one `html` block; or, with named drawings, none of its own, and a `###` section per drawing, two or more, each named once and holding one `html` block.

- checked_by: tool
- violation: no `html` block; an `html` block under `## Drawing` and `### Paid` under it; `### Open` alone; `### Paid` with no `html` block
- fix: one `html` block; the block under `### Open`, beside `### Paid`; the block right under `## Drawing`, with no `###`; the drawing of the paid bill under `### Paid`
