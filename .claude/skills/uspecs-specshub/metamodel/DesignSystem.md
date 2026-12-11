# DesignSystem

The [DesignComponents](DesignComponent.md) that the channels of kind `ui` draw, with their styles and their scripts. There is one shared by all channels, `design/ds/`, beside `design/channels/`, or one of the [Library](LibrarySpecification.md) of the workspace, `design-systems/<name>/`, which the product names, `- ds: <name>` of `design/_index.md`, in its place, [Design-BR-2](Design.md#design-br-2-it-names-a-design-system-of-the-library-once), with the foundations, the [Tokens](Token.md), and the components that the channels share; and one per channel that has components of its own, `design/channels/<Channel>/ds/`, e.g. `design/channels/TableQR/ds/`. A page of an interaction context loads both, the shared one first, then the viewer that names each part under the mouse, in `.specshub/` of the shared one, `anatomy.css` and `anatomy.js`, which the checker writes from the skill and never reads; `.specshub/` is no part of the design system, see [the format](../format/product.md#overview). It is neither a SpecificationItem nor traced; its components are items. The `_index.md` of the shared one holds its foundations as its body, after the sentence of what it holds: its colour, its type, its space, its shape, and its icons, and the profile of each channel, what its values are for, e.g. touch and dense, or read from afar.

A profile is the set of values of the tokens for one channel of kind `ui`, named by the ID of the channel; the pages of the channel take them, see [Token](Token.md). A theme, such as a dark one, and a layout, by the kind of device or by a range of widths, such as a phone, are sets of values too, which the shells name, see [Shell](Shell.md). The tokens are in the shared design system only: a page takes one set, and a profile holds the values of a channel.

## Fields

| Field                    | Written | Meaning                                                                                                                                                                  |
| ------------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `tokens: Token+`         | file    | `tokens.resolver.json` of the shared one only, in the Design Tokens Format, with a profile per channel, and the themes and the layouts that the shells name; the checker writes `tokens.css` from it, a custom property per token, a set per profile, theme, and layout |
| `styles`                 | file    | `components.css`, the styles of its components, a rule set per component, selected by its tag, with values from the tokens only; none while it has no components          |
| `scripts`                | file    | `components.js`, the custom element of each of its components, a classic script with no `import` or `export`, so that a page opened from a file loads it; the scripts of a channel load after the shared one, and may use what it defines; none while it has no components |
| `assets` (optional)      | file    | `assets.css`, the fonts and the images of its components, such as the icon font and the logo of an app, as `@font-face` rules and custom properties, `--image-…`, embedded as data URIs, so that a page opened from a file loads them; or a font linked where it is published, an `@import` of its stylesheet first, e.g. a face of Google Fonts, which a page loads only with a network, and else draws in the next faces of its token; its values are no tokens, and `components.css` takes them by `var(--image-…)`; the names of the glyphs of an icon font, a custom property each, `--icon-<name>`, named as the source names the glyph, with its code point in hexadecimal, e.g. `--icon-plus: e938;`, which a component reads from the page to draw an icon that an attribute `icon` names, e.g. `icon="plus"`, two or more names drawn one over the other |
| `components: Grouped<DesignComponent>` | folder  | `components/`, a file per component, a [Grouped](Grouped.md), and its `_index.md`, which indexes them                                                                                             |

## Rules

### DesignSystem-BR-1: Styles from the tokens

`components.css` of a design system selects its own components by their tags, after the profile, the theme, or the layout of the page, if any, e.g. `[data-layout="phone"] pos-frame`, and a shared component only inside them, e.g. `tqr-cart-lines primary-button`; it takes every colour and size from the tokens, `var(--…)`, with none of its own, but `0`.

- checked_by: tool, partly
- violation: `tqr-bill-lines { color: #a4461e; padding: 12px }`; `.card { … }`; `primary-button { … }` in `TableQR/ds/components.css`
- fix: `tqr-bill-lines { color: var(--color-accent); padding: var(--space-3) }`; `primary-button` in the shared `components.css`, or `tqr-cart-lines primary-button`

### DesignSystem-BR-2: A custom element per component

`components.js` of a design system defines the custom element of each of its Components by its tag, `customElements.define('<tag>', …)`, and no other; it is a classic script, with no `import` or `export`.

- checked_by: tool
- violation: `tqr-bill-lines` defined, with no component of that tag in its design system; `export class BillLines`
- fix: `TableQR/ds/components/BillLines.md` with `` - tag: `tqr-bill-lines` ``; no `export`

### DesignSystem-BR-3: tokens.css written from the tokens

`tokens.css` is written by the checker from `tokens.resolver.json`, never by hand, and is up to date.

- checked_by: tool
- violation: `tokens.css` edited by hand, or older than a change of the tokens
- fix: `tokens.css` as the checker writes it

### DesignSystem-BR-4: Icons by their names

Each `--icon-<name>` of `assets.css` is the code point of a glyph in hexadecimal; an icon is drawn by its name, and each name in an attribute `icon`, in a drawing or in a script, is an `--icon-` of the assets of the design system of its channel or of the shared one; a component that takes the name of an icon in another attribute, such as the actions of a header, names one of them too.

- checked_by: tool, partly
- violation: `--icon-plus: "\e938";`; `<tqr-tip-chooser icon="heart">`, and no `--icon-heart`; a code point in a drawing, `glyphs="e938"`
- fix: `--icon-plus: e938;`; `--icon-heart` in `TableQR/ds/assets.css`, or an icon that it has; `icon="plus"`

### DesignSystem-BR-5: One of the Library links no product

A design system of the [Library](LibrarySpecification.md), `design-systems/<name>/`, which the shells of several products name, links no item of a product, from its `_index.md` or its components: no upstream, no channel, no use case; what a product needs of it is in the channel design of the product.

- checked_by: tool
- violation: `- upstreams: [ProductManagement]` in a component of `library/design-systems/shop/`, linking an origin of `ordering`
- fix: the upstream removed, or the component moved into the own `ds/` of the channel that needs it
