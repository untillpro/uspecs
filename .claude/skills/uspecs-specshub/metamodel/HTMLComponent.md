# HTMLComponent

A component of an [HTMLDesignSystem](HTMLDesignSystem.md), drawn by a custom element, its `tag`, defined in its script part, `<Name>.js` beside its file, and styled by the rule sets of its style part, `<Name>.css`, selected by that tag, with values from the tokens only, which the checker bundles into `components.js` and `components.css` of its design system; the components it draws itself, such as the icons of a button, are its `uses`, so that a change of one shows which others it reaches.

- extends: [UIComponent](UIComponent.md)

## Fields

| Field                      | Written | Meaning                                                                                                                                                  |
| -------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tag`                      | bullet  | The name of its custom element, in lowercase with a `-`, e.g. `tqr-bill-lines`, in backticks                                                             |
| `uses: HTMLComponent*`     | bullet  | The components that its script draws inside it, e.g. `` [`web/PrimaryButton`] ``, of its design system or, for a component of an extension, of the design system it extends; none for a component that draws no other |

## Rules

### HTMLComponent-BR-1: Its tag is the name of a custom element, and unique

Its tag is the name of a custom element in backticks: lowercase letters and digits, joined by `-`, with one `-` at least, starting with a letter; no two components have the same tag.

- checked_by: tool
- violation: `- tag: BillLines`; `- tag: lines`; two components with `- tag: tqr-bill-lines`
- fix: `` - tag: `tqr-bill-lines` ``

### HTMLComponent-BR-2: The tag of a component of an extension starts with the short name of its channel

The tag of a component of the extension of a channel starts with a short name of that channel, the same for all its components, e.g. `pos-` or `tqr-`; the tag of a component of a design system starts with none of these names.

- checked_by: tool, partly
- violation: `article-tile` beside `tqr-bill-lines` in `TableQR/ds/`; `tqr-primary-button` in `design/ds/web/`
- fix: `tqr-article-tile`; `primary-button`

### HTMLComponent-BR-3: `uses` names the components that its script draws

`uses` names the components that its script draws inside it, each once, of its design system or, for a component of an extension, of the design system it extends too, and not itself; a tag of another component that its script part, `<Name>.js`, writes is in its `uses`, and so is a component that it draws through a helper of the script, such as a function that draws an icon.

- checked_by: tool, partly
- violation: `tqr-frame` writes `<primary-button>` in its code, and its file has no `uses`; `- uses: [`TableQR/Frame`]` in `TableQR/ds/components/Frame.md`; `- uses: [`Kiosk/CartLines`]` in `TableQR/ds/components/CartLines.md`
- fix: `` - uses: [`web/PrimaryButton`] ``; no component of another channel, nor the component itself
