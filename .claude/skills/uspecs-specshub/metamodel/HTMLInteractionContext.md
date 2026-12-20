# HTMLInteractionContext

An interaction context of a channel that draws with an [HTMLDesignSystem](HTMLDesignSystem.md), which supports it: its drawing puts together the components of the design system of its channel and of its extension, custom elements of HTML, with example content, and its parts say what each does there and the fields of the model that it shows. The checker writes its anatomy beside its file, `ic/<ID>.html`, see [UIChannelDesign](UIChannelDesign.md).

- extends: [UIInteractionContext](UIInteractionContext.md)

## Fields

| Field                               | Written | Meaning                                                                                                                                                                           |
| ----------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `drawing`                           | section | `## Drawing`: one `html` block of the custom elements of the design system of its channel and of its extension, with example content, the frame of the channel around it; or, for a place that shows otherwise in some situations, a named drawing for each, two or more, a `###` with its name, e.g. `### At a table`, and its `html` block, the first the one its page opens at |
| `parts: Part+`                      | section | `## Parts`: a bullet per component that its drawings use, any of them, but the frame, see [Part](Part.md)                                                                         |

The drawing is HTML of components only, and the interaction context has no script of its own: a behaviour is in a component, written once in the design system, and the moves between interaction contexts are their links, `leads_to`. A named drawing shows the place in a situation in which it shows otherwise, e.g. an order at a table and one in direct sales, or a list filtered and one not; it is drawn with the attributes of its components, and its page switches between the drawings as it does between the themes and the layouts, see [UIDesignSystem](UIDesignSystem.md); the parts are one list for all of them. Its drawings show the text of the product as the product shows it, its labels and its messages, which the rules of the writing of the specification do not reach, such as its punctuation and the case of its labels; the example content is made up, the names and the amounts that a person would see.

## Rules

### HTMLInteractionContext-BR-1: Its drawings use only components of its design system

Each custom element of its drawings, a tag with a `-`, is the tag of a component of the design system of its channel, or of its extension; and none takes `title`, a global attribute of HTML that the browser shows as a tooltip over all of the element, which hides the tip of each part inside it on its page.

- checked_by: tool
- violation: `<tqr-tip-chooser>`, and no component with that tag; `<kiosk-cart>` of the extension of the Kiosk; `<tqr-frame title="Table 12">`
- fix: a component `TipChooser` with `- tag: tqr-tip-chooser` in `TableQR/ds/components/`; a component of the extension of the QR app, or of the design system it names; `<tqr-frame heading="Table 12">`, the attribute named otherwise

### HTMLInteractionContext-BR-2: It has a Part for each component that its drawings use

`## Parts` holds a Part for each component that its drawings use, any of them, but the frame of its channel, each once, and none for a component that no drawing uses.

- checked_by: tool
- violation: `<tqr-bill-lines>` in the drawing, and no part `` [`TableQR/BillLines`] ``
- fix: `` - [`TableQR/BillLines`]: the lines of the bill; shows [`BillLine`].(article, quantity, price) ``

### HTMLInteractionContext-BR-3: It has one drawing, or several named ones

`## Drawing` holds one `html` block; or, with named drawings, none of its own, and a `###` section per drawing, two or more, each named once and holding one `html` block.

- checked_by: tool
- violation: no `html` block; an `html` block under `## Drawing` and `### Paid` under it; `### Open` alone; `### Paid` with no `html` block
- fix: one `html` block; the block under `### Open`, beside `### Paid`; the block right under `## Drawing`, with no `###`; the drawing of the paid bill under `### Paid`
