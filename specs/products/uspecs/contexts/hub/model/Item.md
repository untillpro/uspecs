# Item

An item of a product, of any kind of the format, such as a goal, an actor, an entity, a use case, a path, a step, or a Scenario, with its ID, its name, and its status as the files of the product write them.

- status: approved
- type: Entity
- identity: its product and its qualified ID, e.g. `shop:UC-3` or `shop:payment/Payment`, its key in the tabs, the stars, the worksets, and `--open`, which takes it by its hub too, e.g. `shop/shop:UC-3`, as the counters of the IDs name the product, and refuses the name of another hub
- owner: [`Product`]
- fields:
  - status: one of `Proposed`, `Approved`, `Deferred`, `Rejected`, as its file writes it; for a path or a step, that of its use case
  - flag?: one of `Implemented`, `Verified`, of a Scenario alone, the tag after its status, `@implemented` or `@verified`, as its file writes it
  - progress?: one of `Open`, `Partly`, `Implemented`, `Verified`, how far a Scenario, a use case, or a goal is implemented, computed by [Item-BR-2]
  - links*: [`Item`], the items that it links, each upstream marked
  - open_questions*: [`OpenQuestion`], the questions in its text that are not answered yet
  - body?: text(65535), what its file writes after its fields, up to its next item or `##`, but its link definitions: its paragraphs, lists, tables, fenced code, and quotes; the rows of a lookup

## Rules

### Item-BR-1: Links within its product

An item links only items of its own product.

- upstreams:
  - [USPECSUI]
    - part: README.md, An item is named by its product
- status: approved

### Item-BR-2: How far it is implemented

How far an item is implemented follows from the flags of the Scenarios of its product alone, as the format has it, with no code read.

- upstreams: [Maxim]
- status: approved

Of each kind:

- a Scenario is `Verified` or `Implemented` by its flag, and `Open` with none
- a use case is `Verified` when each of its paths has a Scenario and every Scenario of it is, `Implemented` when each path has one and every one is `Implemented` or `Verified`, `Partly` when one is flagged but it is not so far, and `Open` when none is
- a Journey follows likewise from the use cases that its steps name, and a goal from the use cases directly downstream of it, the Journeys among them not counted
- a Scenario or a use case that is deferred or rejected is not counted, and has no progress; a deferred or a rejected Scenario covers the path that it names all the same
- a use case with no Scenario that counts, and a goal of such use cases alone, has no progress, as nobody has said how far it is

[`Product`]: Product.md
[Item-BR-2]: #item-br-2-how-far-it-is-implemented
[`Item`]: Item.md
[`OpenQuestion`]: OpenQuestion.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
