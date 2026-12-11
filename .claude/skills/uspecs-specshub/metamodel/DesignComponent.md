# DesignComponent

A reusable part of the screens of the channels of kind `ui`, e.g. the lines of a bill, a button, or the frame of an app. Not a component of a code base, as C4 has it, a line of `## Components` of a [ProjectSpecification](ProjectSpecification.md) or a [Subsystem](Subsystem.md). It is a file in `components/` of a design system, named by its ID: of the design system of its channel when one channel draws it, e.g. `design/channels/TableQR/ds/components/BillLines.md`, linked as `` [`TableQR/BillLines`] ``, or of the shared one when the channels share it, e.g. `design/ds/components/PrimaryButton.md`, linked as `` [`ds/PrimaryButton`] ``. A component of a channel shares the namespace of the interaction contexts of its channel, so the component that draws the frame of a channel is named `Frame`, not `Shell`, which names the [Shell](Shell.md). Its description says what it is, the first half of the tip of each part that places it. It is drawn by a custom element, its `tag`, defined in its script part, `<Name>.js` beside its file, and styled by the rule sets of its style part, `<Name>.css`, selected by that tag, with values from the tokens only, which the checker bundles into `components.js` and `components.css` of its design system, see [DesignSystem](DesignSystem.md); the components it draws itself, such as the icons of a button, are its `uses`, so that a change of one shows which others it reaches.

- extends: [DesignItem](DesignItem.md)

## Fields

| Field                | Written | Meaning                                                                                                                                                  |
| -------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tag`                | bullet  | The name of its custom element, in lowercase with a `-`, e.g. `tqr-bill-lines`, in backticks                                                             |
| `uses: DesignComponent*`   | bullet  | The components that its script draws inside it, e.g. `` [`ds/PrimaryButton`] ``, of its design system or of the shared one; none for a component that draws no other |

## Rules

### DesignComponent-BR-1: Its tag

Its tag is the name of a custom element in backticks: lowercase letters and digits, joined by `-`, with one `-` at least, starting with a letter; no two components have the same tag.

- checked_by: tool
- violation: `- tag: BillLines`; `- tag: lines`; two components with `- tag: tqr-bill-lines`
- fix: `` - tag: `tqr-bill-lines` ``

### DesignComponent-BR-2: Its tag names its channel

The tag of a component of a channel starts with a short name of that channel, the same for all its components, e.g. `pos-` or `tqr-`; the tag of a shared component starts with none of these names.

- checked_by: tool, partly
- violation: `article-tile` beside `tqr-bill-lines` in `TableQR/ds/`; `tqr-primary-button` in the shared `ds/`
- fix: `tqr-article-tile`; `primary-button`

### DesignComponent-BR-3: In the design system it belongs to

A component that the interaction contexts of one channel alone draw is in the design system of that channel; a component of a role that two or more channels have, such as a button, an icon, or a card, is in the shared one, styled by the profile of each channel.

- checked_by: agent
- violation: `ds/BillLines`, drawn only by the QR app; a button of the same role in `TableQR/ds/` and in `Kiosk/ds/`
- fix: `TableQR/BillLines`; `ds/PrimaryButton`, which both draw

### DesignComponent-BR-4: The components it draws

`uses` names the components that its script draws inside it, each once, of its design system or, for a component of a channel, of the shared one too, and not itself; a tag of another component that its script part, `<Name>.js`, writes is in its `uses`, and so is a component that it draws through a helper of the script, such as a function that draws an icon.

- checked_by: tool, partly
- violation: `tqr-frame` writes `<primary-button>` in its code, and its file has no `uses`; `- uses: [`TableQR/Frame`]` in `TableQR/ds/components/Frame.md`; `- uses: [`Kiosk/CartLines`]` in `TableQR/ds/components/CartLines.md`
- fix: `` - uses: [`ds/PrimaryButton`] ``; no component of another channel, nor the component itself

### DesignComponent-BR-5: It opens with what it is

Its description opens with what it is, a clause of about 150 characters, 200 at most, up to its first `.`, `;`, or `:` outside backticks, before its details; the anatomy of an interaction context shows that clause alone in the tip of the component, and the whole description in the list of its parts under the drawing, so that a tip never hides the drawing.

- checked_by: tool
- violation: "The tree of the side bar, the hub whole, the line of the hub, its name, muted, and at its right end Collapse all, an icon, its name its tooltip, then its sections, each a head in caps, its count, and a twisty that folds it, Products, ..."
- fix: "The tree of the side bar, with the hub whole: the line of the hub, its name, muted, ..."
