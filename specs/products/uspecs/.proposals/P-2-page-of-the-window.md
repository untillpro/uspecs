# P-2: What a page of the window shows

## Problem

What a page of the window shows has no element that types it: its sections, its tables, and their order.

- Seen in: the page of an item, of a group, and of a product, which are what uspecsui is for
- Rule: none; a ModelElement has fields, not the sections of a view
- Met in: specshub 0.7
- Closed in: specshub 0.8

## Before

The workaround, as the specification had it: [UC-4-R1](../contexts/browse/uc/UC-4.md#uc-4-r1-the-page-of-an-item) to [UC-4-R4](../contexts/browse/uc/UC-4.md#uc-4-r4-the-page-of-a-group) say them in prose.

```markdown
### UC-4-R1: The page of an item

The page of an item shows its kind, its ID, its name, its status, its fields, and its body, with every link clickable; then its sections, each under a rule, its heading in capitals and its count, and folded by a click on its head: what its kind holds, such as the paths and the requirements of a use case, or the fields and the rules of an element, then its links, what links it, its open questions, …
```

## After

The items once the model changed, as the specification has them: the design of the product, since 0.8, an interaction context per page of the window, [`Window/Item`](../design/channels/Window/ic/Item.md), [`Window/Collection`](../design/channels/Window/ic/Collection.md), and [`Window/Product`](../design/channels/Window/ic/Product.md), with its drawing and its parts, each the component that shows a part of the page.

```markdown
## Parts

- [`Window/ItemHeader`]: names the item, its kind, its context, and its status, with its description and its fields, and stars it, [UC-4-2], [UC-9-1], [UC-9-2]; shows [`Item`].status
- [`Window/ItemBody`]: the body of the item: right after its fields, under no heading of its own, …
- [`Window/PageSections`]: the sections of the page of an item of two sections or more: each with its count, over the page as it scrolls, …
- [`Window/PageSection`]: a section of the page of an item: Fields, Rules, Entity grants, Channel grants, Drawing, Parts, Links, Linked by, or Open questions, and on the page of a use case Conditions, Paths, and Requirements, …
```

UC-4-R1 to UC-4-R4 stay, as the requirements that the pages meet.

## Change

A kind of ModelElement for a view or a document, with its sections; closed otherwise: in 0.6, a document is the Entity it records, or a ValueObject, with the fields it shows, and in 0.8, a screen is an interaction context of the design of its channel, with its drawing and its parts.
