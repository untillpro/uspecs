# Shell

The frame of a channel of kind `ui`: what stays around its interaction contexts, its layout and its navigation, and where the channel starts. It is `Shell.md` in the folder of its channel, its ID `Shell`, e.g. `` [`TableQR/Shell`] ``; its description says its layout and its navigation, and the component that draws it is around the drawing of each interaction context of the channel.

A channel may have several themes, e.g. a light one and a dark one, and several layouts, by the kind of device it runs on, e.g. a tablet and a phone, or by a range of widths of one kind, e.g. a desktop and a laptop, where a frame folds its menu; the shell names them, and the tokens give the values of each, see [Token](Token.md). A page of the anatomy sets them on `<html>`, `data-theme` and `data-layout`, as it sets the profile of its channel, `data-profile`, and switches between them; `components.css` arranges each component per layout, by `[data-layout="phone"]`, and hides what a layout lacks, so that an interaction context has one drawing for all its layouts, or several named ones, see [InteractionContext](InteractionContext.md).

- extends: [DesignItem](DesignItem.md)

## Fields

| Field                  | Written | Meaning                                                                                                                                                                                                                         |
| ---------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `component: DesignComponent` | bullet  | The component that draws the frame, e.g. `` [`TableQR/Frame`] ``, of the design system of the channel or of the shared one                                                                                                                                                                 |
| `start: Start*`        | bullet  | Where the channel starts: a sub-bullet per interaction context, its link, then `, when` and the condition, e.g. ``[`TableQR/Menu`], when the guest scans the code of a table``; one alone may have no condition; none while the place where the channel starts is not designed yet, which its description then names |
| `themes` (optional)    | bullet  | Its themes, contexts of the modifier `theme` of the tokens, separated by commas, the first its default, e.g. `light, dark`; none for one theme, the values of the base and of its profile                                       |
| `layouts` (optional)   | bullet  | Its layouts, by the kind of device or by a range of widths, contexts of the modifier `layout` of the tokens, separated by commas, the first its default, e.g. `tablet, phone`; none for one layout                                                     |
| `ds` (optional)        | bullet  | In a workspace, the design system of the [Library](LibrarySpecification.md) that the channel draws with, by its name, e.g. `shop`, `design-systems/shop/` of the Library, in place of `design/ds/` of the product; the shells of a product name the same one |

## Rules

### Shell-BR-1: Where the channel starts

`start`, when it is written, has a sub-bullet per interaction context of its channel where the channel starts: its link, then `, when` and the condition; only a start that is the one of its channel may have no condition. A shell with no `start` names in its description where its channel starts.

- checked_by: tool
- violation: `- start: [`TableQR/Menu`]` with a second start under it; a start in another channel
- fix: `- start:` with `` - [`TableQR/Menu`], when the guest scans the code of a table `` under it

### Shell-BR-2: Its component frames each interaction context

Its component is of the design system of its channel, or of the shared one, and each drawing of each interaction context of its channel, named or not, is one element, the tag of that component, with the rest inside it.

- checked_by: tool
- violation: the drawing of `ic/Bill.md` starts with `<tqr-bill-lines>`, outside `<tqr-frame>`; `- component: [`Kiosk/Frame`]` in `TableQR/Shell.md`
- fix: `<tqr-frame>` around the drawing; a component of `TableQR/ds/`

### Shell-BR-3: Its themes and its layouts are in the tokens

Each name of `themes` is a context of the modifier `theme` of the tokens, and each name of `layouts` a context of the modifier `layout`, in lowercase kebab-case, each once.

- checked_by: tool
- violation: `- themes: light, dark`, and the tokens have no modifier `theme`; `- layouts: Tablet`
- fix: the modifier `theme` with the contexts `light` and `dark`; `- layouts: tablet`

### Shell-BR-4: It names a design system of the Library

The `ds` of a shell names a design system of `design-systems/` of the Library of the workspace; then the product has no `design/ds/`, and every shell of it that names one names the same.

- checked_by: tool
- violation: `- ds: shp`, where the Library has `design-systems/shop/`; `- ds: shop` in a product that keeps `design/ds/`
- fix: `- ds: shop`; `design/ds/` moved into the Library, or the `ds` removed
