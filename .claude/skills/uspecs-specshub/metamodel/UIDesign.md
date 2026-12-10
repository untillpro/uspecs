# UIDesign

The design of a channel of kind `ui`: its [Shell](Shell.md), `Shell.md`, its design system, `ds/`, with the [DesignComponents](DesignComponent.md) of the channel, and its [InteractionContexts](InteractionContext.md), a file each in `ic/`; its `_index.md` indexes its Shell, and `ic/_index.md` its interaction contexts with their anatomy. The checker writes next to each interaction context its anatomy, `ic/<ID>.html`: its drawing, in the shell of the channel and with the values of its profile, each part named under the mouse, with what its component is and what it does there; and next to the `_index.md`, `index.html`, the navigation map of the channel, from where it starts. The pages open from a file, with no server: they load the shared design system and the one of the channel, then the viewer, `anatomy.css` and `anatomy.js` of `design/ds/.specshub/`, by relative paths, with classic scripts only.

- extends: [ChannelDesign](ChannelDesign.md)

## Fields

| Field                                       | Written | Meaning                                                                                   |
| ------------------------------------------- | ------- | ----------------------------------------------------------------------------------------- |
| `shell: Shell`                              | file    | Its frame, `Shell.md`, with where the channel starts                                      |
| `design_system: DesignSystem` (optional)    | folder  | `ds/`, the components of the channel, see [DesignSystem](DesignSystem.md)                 |
| `interaction_contexts: Grouped<InteractionContext>` | folder  | `ic/`, a [Grouped](Grouped.md), the places of the channel, a file each, named by its ID, e.g. `ic/Bill.md`         |

## Rules

### UIDesign-BR-1: A shell for its interaction contexts

A channel design of kind `ui` with interaction contexts has a Shell.

- checked_by: tool
- violation: `design/channels/TableQR/` with `ic/Bill.md`, and no `Shell.md`
- fix: `Shell.md`, with the component of its frame and where the channel starts

### UIDesign-BR-2: The anatomy written from the files

The anatomy of each interaction context, `ic/<ID>.html`, and the navigation map, `index.html`, are written by the checker from the files of the design, and the viewer that they link, `design/ds/.specshub/`, from the skill, never by hand, and are up to date; the page of an interaction context that is gone is removed.

- checked_by: tool
- violation: `ic/Bill.html` edited by hand; `ic/Menu.html` after `ic/Menu.md` was removed; `ds/.specshub/anatomy.js` older than the viewer of the skill
- fix: the pages and the viewer as the checker writes them
