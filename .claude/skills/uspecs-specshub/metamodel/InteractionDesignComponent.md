# InteractionDesignComponent

A reusable part of what the channels of a design system show or offer, e.g. the lines of a bill, a button, or the frame of an app. Not a component of a code base, as C4 has it, a line of `## Components` of a [ProjectSpecification](ProjectSpecification.md) or a [Subsystem](Subsystem.md). It is a file in `components/` of a design system, named by its ID, and qualified by its design system: of the extension of a channel when one channel draws it, e.g. `design/channels/TableQR/ds/components/BillLines.md`, linked as `` [`TableQR/BillLines`] ``, or of a design system when the channels share it, e.g. `design/ds/web/components/PrimaryButton.md`, linked as `` [`web/PrimaryButton`] ``. A component of an extension shares the namespace of the interaction contexts of its channel, so the component that draws the frame of a channel is named `Frame`. Its description says what it is, the first half of the tip of each part that places it; its `when` says the situation that calls for it, shown in the index of `components/`, so that whoever draws a screen picks it from the index alone. Its class is the class of the components of its design system, e.g. an [HTMLComponent](HTMLComponent.md) in an [HTMLDesignSystem](HTMLDesignSystem.md), never written. It is abstract.

- extends: [DesignItem](DesignItem.md)

## Fields

| Field  | Written | Meaning                                                                                                                                                                  |
| ------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `when` | bullet  | The situation that calls for the component, plain text on one line, e.g. `something is missing or wrong, and the person must read it before going on`; not the work that makes a rule matter, as `when` of an [AgentRule](AgentRule.md), nor a formal condition, as `when` of an [EntityGrant](EntityGrant.md) or a [ChannelGrant](ChannelGrant.md) |

## Rules

### InteractionDesignComponent-BR-1: A component of one channel is in its extension, a shared one in the design system

A component that the interaction contexts of one channel alone draw is in the extension of that channel; a component of a role that two or more channels have, such as a button, an icon, or a card, is in the design system they draw with, styled by the profile of each channel.

- checked_by: agent
- violation: `web/BillLines`, drawn only by the QR app; a button of the same role in `TableQR/ds/` and in `Kiosk/ds/`
- fix: `TableQR/BillLines`; `web/PrimaryButton`, which both draw

### InteractionDesignComponent-BR-2: It opens with what it is

Its description opens with what it is, a clause of about 150 characters, 200 at most, up to its first `.`, `;`, or `:` outside backticks, before its details; the anatomy of an interaction context shows that clause alone in the tip of the component, and the whole description in the list of its parts under the drawing, so that a tip never hides the drawing.

- checked_by: tool
- violation: "The tree of the side bar, the hub whole, the line of the hub, its name, muted, and at its right end Collapse all, an icon, its name its tooltip, then its sections, each a head in caps, its count, and a twisty that folds it, Products, ..."
- fix: "The tree of the side bar, with the hub whole: the line of the hub, its name, muted, ..."

### InteractionDesignComponent-BR-3: It says when to choose it

Every component has a `when`, which names a situation, never every situation, and no two components that a channel can draw with have the same `when`: not two of one design system, nor one of an extension and one of the design system it extends; a rejected component, drawn no more, is compared with none. The `when` of the frame of a channel says what it is placed for, as it is around every screen.

- checked_by: tool, partly
- violation: `- when: always`; `- when: the person must be told something` in both `web/Toast` and `web/AlertMessage`
- fix: `- when: something succeeded, and the person can go on without reading it` in `web/Toast`, and `- when: something is missing or wrong, and the person must read it before going on` in `web/AlertMessage`; `- when: a screen of the channel is drawn, as everything else goes inside it` in `TableQR/Frame`

### InteractionDesignComponent-BR-4: Its when is enough to choose by

The `when` lines of the components that a channel can draw with show, for any situation, which one component to use, without opening its file: no two fit the same situation, and where two components are easily confused, their `when` tells them apart. It adds to the description, which says what the component is, and does not repeat it.

- checked_by: agent
- violation: `- when: a message is shown` in `web/AlertMessage`, beside `- when: the person must be told something` in `web/Toast`; `- when: the lines of a bill are shown, each with its quantity and its price`, which the description of `TableQR/BillLines` says
- fix: each `when` names what the other does not fit, e.g. whether the person must read it before going on; `- when: the guest checks what the table ordered, and what of it is still to pay`
