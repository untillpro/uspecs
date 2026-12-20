# UIChannelDesign

The design of a channel with a user interface, such as an app or a web page: the [UIDesignSystem](UIDesignSystem.md) it draws with, its extension, `ds/`, with the components of the channel and its frame, if any, and its interaction contexts, a file each in `ic/`, with their anatomy. Its `_index.md` says `- type: UIChannelDesign`, the design system it names, the themes and the layouts of it that the channel has, if not all, and where the channel starts. The checker writes next to each interaction context its anatomy, `ic/<ID>.html`: its drawing, in the frame of the channel and with the values of its profile, each part named under the mouse, with what its component is and what it does there; and next to the `_index.md`, `index.html`, the navigation map of the channel, from where it starts. The pages open from a file, with no server: they load the design system of the channel and its extension, then the viewer, `anatomy.css` and `anatomy.js` of `.anatomy/` of the design system, by relative paths, with classic scripts only.

- extends: [ChannelDesign](ChannelDesign.md)

## Fields

| Field                                 | Written | Meaning                                                                                                     |
| ------------------------------------- | ------- | ----------------------------------------------------------------------------------------------------------- |
| `ds: UIDesignSystem`                  | bullet  | The design system it draws with, a UI one, e.g. `- ds: web`, an [HTMLDesignSystem](HTMLDesignSystem.md)     |
| `ic: Grouped<UIInteractionContext>`   | folder  | `ic/`, the places of the channel, of the class that its design system supports                              |
| `themes` (optional)                   | bullet  | The themes its drawings offer, names of the themes of the design system it draws with, separated by commas, the first the one they open in, e.g. `- themes: light`; none for all of them |
| `layouts` (optional)                  | bullet  | The layouts its drawings offer, names of the layouts of the design system it draws with, without their sizes, separated by commas, the first the one they open in, e.g. `- layouts: tablet, phone`; none for all of them |

## Rules

### UIChannelDesign-BR-1: Its anatomy is written by the checker from the files

The anatomy of each interaction context, `ic/<ID>.html`, and the navigation map, `index.html`, are written by the checker from the files of the design, and the viewer that they link, `.anatomy/` of the design system that holds the tokens, from the skill, never by hand, and are up to date; the page of an interaction context that is gone is removed.

- checked_by: tool
- violation: `ic/Bill.html` edited by hand; `ic/Menu.html` after `ic/Menu.md` was removed; `.anatomy/anatomy.js` older than the viewer of the skill
- fix: the pages and the viewer as the checker writes them

### UIChannelDesign-BR-2: It offers themes and layouts of its design system

Each name of `themes` that a channel design names is a name of `themes` of the design system it draws with, and each name of `layouts` a name of its `layouts`, without its size, each once; its drawings and the pages of their anatomy offer those alone in their switches, and open in the first of each; with no `themes` or no `layouts`, they offer all of the design system, and open in its first. A channel whose screens never draw a theme or a layout of its design system names those it draws, so that no switch shows it in a look it never has.

- checked_by: tool
- violation: `- layouts: wall` in `KitchenScreen/_index.md`, and the design system names `phone, tablet`; `- themes: light, light`; `- layouts: phone 390x844`, a size in the channel; `- layouts: tablet` with a design system that names no layouts
- fix: `- layouts: tablet, phone`; `- themes: light`; `- layouts: phone`; the layouts in the design system, or no `layouts`
