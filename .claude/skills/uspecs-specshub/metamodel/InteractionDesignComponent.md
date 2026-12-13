# InteractionDesignComponent

A reusable part of what the channels of a design system show or offer, e.g. the lines of a bill, a button, or the frame of an app. Not a component of a code base, as C4 has it, a line of `## Components` of a [ProjectSpecification](ProjectSpecification.md) or a [Subsystem](Subsystem.md). It is a file in `components/` of a design system, named by its ID, and qualified by its design system: of the extension of a channel when one channel draws it, e.g. `design/channels/TableQR/ds/components/BillLines.md`, linked as `` [`TableQR/BillLines`] ``, or of a design system when the channels share it, e.g. `design/ds/web/components/PrimaryButton.md`, linked as `` [`web/PrimaryButton`] ``. A component of an extension shares the namespace of the interaction contexts of its channel, so the component that draws the frame of a channel is named `Frame`. Its description says what it is, the first half of the tip of each part that places it. Its class is the class of the components of its design system, e.g. an [HTMLComponent](HTMLComponent.md) in an [HTMLDesignSystem](HTMLDesignSystem.md), never written. It is abstract.

- extends: [DesignItem](DesignItem.md)

## Rules

### InteractionDesignComponent-BR-1: In the design system it belongs to

A component that the interaction contexts of one channel alone draw is in the extension of that channel; a component of a role that two or more channels have, such as a button, an icon, or a card, is in the design system they draw with, styled by the profile of each channel.

- checked_by: agent
- violation: `web/BillLines`, drawn only by the QR app; a button of the same role in `TableQR/ds/` and in `Kiosk/ds/`
- fix: `TableQR/BillLines`; `web/PrimaryButton`, which both draw

### InteractionDesignComponent-BR-2: It opens with what it is

Its description opens with what it is, a clause of about 150 characters, 200 at most, up to its first `.`, `;`, or `:` outside backticks, before its details; the anatomy of an interaction context shows that clause alone in the tip of the component, and the whole description in the list of its parts under the drawing, so that a tip never hides the drawing.

- checked_by: tool
- violation: "The tree of the side bar, the hub whole, the line of the hub, its name, muted, and at its right end Collapse all, an icon, its name its tooltip, then its sections, each a head in caps, its count, and a twisty that folds it, Products, ..."
- fix: "The tree of the side bar, with the hub whole: the line of the hub, its name, muted, ..."
