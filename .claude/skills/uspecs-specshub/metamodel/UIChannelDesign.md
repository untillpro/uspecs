# UIChannelDesign

The design of a channel with a user interface, such as an app or a web page: the [UIDesignSystem](UIDesignSystem.md) it draws with, its extension, `ds/`, with the components of the channel and its frame, if any, and its interaction contexts, a file each in `ic/`, with their anatomy. Its `_index.md` says `- type: UIChannelDesign`, the design system it names, and where the channel starts. The checker writes next to each interaction context its anatomy, `ic/<ID>.html`: its drawing, in the frame of the channel and with the values of its profile, each part named under the mouse, with what its component is and what it does there; and next to the `_index.md`, `index.html`, the navigation map of the channel, from where it starts. The pages open from a file, with no server: they load the design system of the channel and its extension, then the viewer, `anatomy.css` and `anatomy.js` of `.specshub/` of the design system, by relative paths, with classic scripts only.

- extends: [ChannelDesign](ChannelDesign.md)

## Fields

| Field                                 | Written | Meaning                                                                                                     |
| ------------------------------------- | ------- | ----------------------------------------------------------------------------------------------------------- |
| `ds: UIDesignSystem`                  | bullet  | The design system it draws with, a UI one, e.g. `- ds: web`, an [HTMLDesignSystem](HTMLDesignSystem.md)     |
| `ic: Grouped<UIInteractionContext>`   | folder  | `ic/`, the places of the channel, of the class that its design system supports                              |
| `layout` (optional)                   | bullet  | The layout its drawings open in, one of the layouts of the design system it draws with, e.g. `- layout: tablet`; none for the first of them |

## Rules

### UIChannelDesign-BR-1: The anatomy written from the files

The anatomy of each interaction context, `ic/<ID>.html`, and the navigation map, `index.html`, are written by the checker from the files of the design, and the viewer that they link, `.specshub/` of the design system that holds the tokens, from the skill, never by hand, and are up to date; the page of an interaction context that is gone is removed.

- checked_by: tool
- violation: `ic/Bill.html` edited by hand; `ic/Menu.html` after `ic/Menu.md` was removed; `.specshub/anatomy.js` older than the viewer of the skill
- fix: the pages and the viewer as the checker writes them

### UIChannelDesign-BR-2: It opens in a layout of its design system

The layout that a channel design names, `layout`, is one name of `layouts` of the design system it draws with, which its drawings and the pages of their anatomy open in, the switch offering the others; with none, they open in the first layout of the design system.

- checked_by: tool
- violation: `- layout: wall` in `KitchenScreen/_index.md`, and the design system names `phone, tablet`; `- layout: tablet` with a design system that names no layouts
- fix: `- layout: tablet`; the layouts in the design system, or no `layout`
