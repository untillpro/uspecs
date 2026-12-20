# HTMLDesignSystem

A UI design system whose components are custom elements of HTML, with their styles and their scripts, which the checker bundles, and whose interaction contexts are drawn in HTML, [HTMLInteractionContexts](HTMLInteractionContext.md). HTML is the medium of the drawing, not of the product: one may describe any UI, a native one too, e.g. an `<ios-tab-bar>` drawn in HTML, so a channel never draws with two classes of design systems. Its `_index.md` says `- type: HTMLDesignSystem`. A page of an interaction context loads the design system of its channel, then its extension, then the viewer that names each part under the mouse, in `.anatomy/` of the design system, `anatomy.css` and `anatomy.js`, which the checker writes from the skill and never reads; `.anatomy/` is no part of the design system, see [the format](../format/product.md#overview).

- extends: [UIDesignSystem](UIDesignSystem.md)

## Fields

| Field                    | Written | Meaning                                                                                                                                                                  |
| ------------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `supports: HTMLInteractionContext` | class | The interaction contexts of a channel that draws with it are [HTMLInteractionContexts](HTMLInteractionContext.md), each with its drawing in HTML and its parts |
| `tokens_css`             | file    | `tokens.css`, written by the checker from `tokens.resolver.json`, a custom property per token, a set per profile, theme, and layout                                      |
| `styles`                 | file    | `components.css`, the styles of its components, written by the checker from the parts, `_shared.css` first, then the `.css` part of each component in the order of their names; none while it has no components |
| `scripts`                | file    | `components.js`, the custom element of each of its components, a classic script with no `import` or `export`, so that a page opened from a file loads it, written by the checker from the parts: one function, `(function () { … })();`, around `_shared.js` first, then the `.js` part of each component in the order of their names, so that the parts share what `_shared.js` declares with no globals; the scripts of an extension load after those of the design system it extends, and may use what it defines; none while it has no components |
| `parts`                  | file    | The sources of the bundles, in `components/`: beside the file of each component, `<Name>.css`, its styles, a rule set per tag, if it has any, and `<Name>.js`, its custom element, a piece of the function of `components.js` with no wrapper of its own; and in `components/` itself, what the components share, `_shared.css` and `_shared.js`, each optional |
| `assets` (optional)      | file    | `assets.css`, the fonts and the images of its components, such as the icon font and the logo of an app, as `@font-face` rules and custom properties, `--image-…`, embedded as data URIs, so that a page opened from a file loads them; or a font linked where it is published, an `@import` of its stylesheet first, e.g. a face of Google Fonts, which a page loads only with a network, and else draws in the next faces of its token; its values are no tokens, and `components.css` takes them by `var(--image-…)`; the names of the glyphs of an icon font, a custom property each, `--icon-<name>`, named as the source names the glyph, with its code point in hexadecimal, e.g. `--icon-plus: e938;`, which a component reads from the page to draw an icon that an attribute `icon` names, e.g. `icon="plus"`, two or more names drawn one over the other |
| `components: Grouped<HTMLComponent>` | folder  | `components/`, a file per [HTMLComponent](HTMLComponent.md), with its parts, and its `_index.md`, which indexes them                                                                    |

## Rules

### HTMLDesignSystem-BR-1: A style selects its component by its tag, and takes every colour and size from the tokens

The style part of a component, `<Name>.css` beside its file, selects its component by its tag, after the profile, the theme, or the layout of the page, if any, e.g. `[data-layout="phone"] pos-frame`, and a component of the design system that it extends only inside it, e.g. `tqr-cart-lines primary-button`; `_shared.css` selects the components of its design system alike, for what several of them share, such as a rule for the icons of all; each takes every colour and size from the tokens, `var(--…)`, with none of its own, but `0`.

- checked_by: tool, partly
- violation: `tqr-bill-lines { color: #a4461e; padding: 12px }`; `.card { … }`; `primary-button { … }` in `TableQR/ds/components/_shared.css`; `tqr-cart-lines .total { … }` in `TableQR/ds/components/BillLines.css`
- fix: `tqr-bill-lines { color: var(--color-accent); padding: var(--space-3) }`; `primary-button` in `PrimaryButton.css` of the design system that the channel names, or `tqr-cart-lines primary-button` in `CartLines.css`; `tqr-cart-lines .total` in `CartLines.css`

### HTMLDesignSystem-BR-2: Each component defines its custom element, once

Each component of a design system has its script part, `<Name>.js` beside its file, which defines its custom element by its tag, `customElements.define('<tag>', …)`, once, and no other; `_shared.js` defines none, and holds what the parts share, such as the helpers that draw an icon. A part is a piece of the one function of `components.js`, with no wrapper of its own and no `import` or `export`, so that the bundle is a classic script.

- checked_by: tool
- violation: `BillLines.md` with no `BillLines.js` beside it; `customElements.define('tqr-cart-lines', …)` in `BillLines.js`; `customElements.define('tqr-bill-lines', …)` with no component of that tag in its design system; `export class BillLines`
- fix: `BillLines.js` with `customElements.define('tqr-bill-lines', …)`; each custom element in the part of its component; `TableQR/ds/components/BillLines.md` with `` - tag: `tqr-bill-lines` ``; no `export`

### HTMLDesignSystem-BR-3: `tokens.css` is written from the tokens

`tokens.css` is written by the checker from `tokens.resolver.json`, never by hand, and is up to date.

- checked_by: tool
- violation: `tokens.css` edited by hand, or older than a change of the tokens
- fix: `tokens.css` as the checker writes it

### HTMLDesignSystem-BR-4: An icon is drawn by a name of its assets

Each `--icon-<name>` of `assets.css` is the code point of a glyph in hexadecimal; an icon is drawn by its name, and each name in an attribute `icon`, in a drawing or in a script, is an `--icon-` of the assets of the design system of its channel or of its extension; a component that takes the name of an icon in another attribute, such as the actions of a header, names one of them too.

- checked_by: tool, partly
- violation: `--icon-plus: "\e938";`; `<tqr-tip-chooser icon="heart">`, and no `--icon-heart`; a code point in a drawing, `glyphs="e938"`
- fix: `--icon-plus: e938;`; `--icon-heart` in `TableQR/ds/assets.css`, or an icon that it has; `icon="plus"`

### HTMLDesignSystem-BR-5: The bundles are written from the parts

`components.css` and `components.js` of a design system, or of an extension, with components are written by the checker from its parts, never by hand, and are up to date: `_shared` first, then the part of each component in the order of their names, which is the order of its index, the scripts in one function; each opens with a line that says so. A part is beside the file of its component and named as it, `<Name>.css` or `<Name>.js`, or is `_shared.css` or `_shared.js` in `components/` itself; a design system with no components has no bundles and no parts. As the script parts share one function, no two declare the same name at their top level, by `function`, `var`, `let`, `const`, or `class`, as one would replace the other, or stop the script.

- checked_by: tool
- violation: `components.css` edited by hand, or older than a change of a part; `TableQR/ds/components/Tip.css` with no `Tip.md`; `components.js` or `_shared.js` in a design system with no components; `function total` at the top of `BillLines.js` and of `CartLines.js`
- fix: the change made in the part, then `uspecs.py fix`, which writes the bundles; `Tip.css` named as its component, `TipChooser.css`; the bundles removed by `uspecs.py fix`, and `_shared.js` removed; one of them renamed, or the function kept in `_shared.js` alone
