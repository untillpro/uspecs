# UIDesignSystem

A design system of user interfaces: the foundations of the screens of the channels that draw with it, its colour, its type, its space, its shape, and its icons, the [Tokens](Token.md) that hold their values, and the components of a UI. Its `_index.md` holds its foundations as its body, after the sentence of what it holds and its fields, with the profile of each channel that draws with it, what its values are for, e.g. touch and dense, or read from afar. It is abstract: a concrete class says the medium of its components, e.g. [HTMLDesignSystem](HTMLDesignSystem.md).

A profile is the set of values of the tokens for one channel that draws with it, a [UIChannelDesign](UIChannelDesign.md), named by the ID of the channel; the pages of the channel take them. A theme, such as a dark one, and a layout, by the kind of device or by a range of widths, such as a phone, are sets of values too, which it names in `themes` and `layouts`. The tokens are in the design system that a channel names, never in the extension of a channel: a page takes one set, and a profile holds the values of a channel.

A channel may have several themes, e.g. a light one and a dark one, and several layouts, by the kind of device it runs on, e.g. a tablet and a phone, or by a range of widths of one kind, e.g. a desktop and a laptop, where a frame folds its menu. A channel that draws with it offers them all, or those it names, `themes` and `layouts` of its [UIChannelDesign](UIChannelDesign.md); a page of the anatomy sets them on `<html>`, `data-theme` and `data-layout`, as it sets the profile of its channel, `data-profile`, and switches between those of its channel; a component arranges itself per layout, and hides what a layout lacks, so that an interaction context has one drawing for all its layouts, or several named ones, see [HTMLInteractionContext](HTMLInteractionContext.md).

- extends: [InteractionDesignSystem](InteractionDesignSystem.md)

## Fields

| Field                       | Written | Meaning                                                                                                                                                                                         |
| --------------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tokens: Token+` (optional) | file    | `tokens.resolver.json`, in the Design Tokens Format, with a profile per channel that draws with it, and its themes and its layouts, see [Token](Token.md); none in the extension of a channel |
| `frame: UIComponent` (optional) | bullet | The component around every interaction context of a channel that draws with it, e.g. `` [`TableQR/Frame`] ``, its link; in the design system, or in the extension of the channel, one of the two |
| `themes` (optional)         | bullet  | Its themes, contexts of the modifier `theme` of the tokens, separated by commas, the first its default, e.g. `light, dark`; none for one theme, the values of the base and of its profile     |
| `layouts` (optional)        | bullet  | Its layouts, by the kind of device or by a range of widths, contexts of the modifier `layout` of the tokens, separated by commas, the first its default, e.g. `tablet, phone`, each with the size of its screen after its name, if it has one, `<width>x<height>` in CSS pixels, e.g. `phone 390x844`, at which the drawings of the interaction contexts, their anatomy, and the frame of a channel alone, empty, are drawn inside the outline of a device, never a component alone; none for one layout |
| `components: Grouped<UIComponent>` | folder | `components/`, the components of a UI                                                                                                                                              |

## Rules

### UIDesignSystem-BR-1: Its frame frames each interaction context

The frame of a channel is named once, by the design system that the channel names or by its extension, and is a component of the one that names it; each drawing of each interaction context of the channel, named or not, is one element of the frame, with the rest inside it.

- checked_by: tool
- violation: the drawing of `ic/Bill.md` starts with `<tqr-bill-lines>`, outside `<tqr-frame>`; `- frame: [`Kiosk/Frame`]` in `TableQR/ds/_index.md`; a frame in `design/ds/web/_index.md` and another in `TableQR/ds/_index.md`
- fix: `<tqr-frame>` around the drawing; a component of `TableQR/ds/`; one frame, in the extension when the channels of the design system are framed otherwise

### UIDesignSystem-BR-2: Its themes and its layouts are in the tokens

Each name of `themes` is a context of the modifier `theme` of its tokens, and each name of `layouts` a context of the modifier `layout`, in lowercase kebab-case, each once; a layout may give the size of its screen after its name, `<width>x<height>` in CSS pixels, each a whole number above zero, and nothing else, and only its name is the context of the tokens and the value of `data-layout`.

- checked_by: tool
- violation: `- themes: light, dark`, and the tokens have no modifier `theme`; `- layouts: Tablet`; `- layouts: phone 390 x 844`; `- layouts: phone 0x844`
- fix: the modifier `theme` with the contexts `light` and `dark`; `- layouts: tablet`; `- layouts: phone 390x844`
