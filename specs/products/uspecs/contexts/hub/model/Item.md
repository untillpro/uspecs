# Item

An item of a product, of any kind of the format, such as a goal, an actor, an entity, a use case, a path, a step, or a Scenario, with its ID, its name, and its status as the files of the product write them.

- status: approved
- type: Entity
- identity: its product and its qualified ID, e.g. `shop:UC-3` or `shop:payment/Payment`, its key in the tabs, the stars, the worksets, and `--open`, which takes it by its hub too, e.g. `shop/shop:UC-3`, the hub named by `name:` of its `hub.yml`, as the counters of the IDs name the product, and refuses the name of another hub, and any name when the folder opened is in no specifications hub, or its `hub.yml` has no `name:`
- owner: [`Product`]
- fields:
  - status: one of `Proposed`, `Approved`, `Deferred`, `Rejected`, as its file writes it; for a path or a step, that of its use case
  - flag?: one of `Implemented`, `Verified`, of a Scenario alone, the tag after its status, `@implemented` or `@verified`, as its file writes it
  - progress?: one of `Open`, `Partly`, `Implemented`, `Verified`, how far a Scenario, a use case, or a goal is implemented, or an item that no Scenario verifies and that writes it, computed by [Item-BR-2]
  - links*: [`Item`], the items that it links, each upstream marked
  - under?: [`Item`], of an element of a model, a goal, or a requirement, the item that the tree shows it under, computed by [Item-BR-3]
  - open_questions*: [`OpenQuestion`], the questions in its text that are not answered yet
  - contradictions*: what it states that it departs from in its sources
    - source: [`Item`], the ExternalSpec that a Normative item departs from, as a line of `contradicts` of its upstream says
    - part?: string(255), the part of the source that the upstream names, e.g. `R-QR-9`
    - says: text(2000), what the source says
    - why: text(2000), why the item departs from it, after `; `
  - body?: text(65535), what its file writes after its fields, up to its next item or `##`, but its link definitions: its paragraphs, lists, tables, fenced code, and quotes; the rows of a lookup

## Rules

### Item-BR-1: Links within its product

An item links only items of its own product.

- upstreams:
  - [USPECSUI]
    - part: README.md, An item is named by its product
- status: approved

### Item-BR-2: How far it is implemented

How far an item is implemented follows from the flags of the Scenarios of its product, and from the progress that an item with no Scenario writes itself, `- progress:`, as the format has it, with no code read.

- upstreams: [Maxim]
- status: approved

Of each kind:

- a Scenario is `Verified` or `Implemented` by its flag, and `Open` with none
- a use case is `Verified` when each of its paths has a Scenario and every Scenario of it is, `Implemented` when each path has one and every one is `Implemented` or `Verified`, `Partly` when one is flagged but it is not so far, and `Open` when none is
- a Journey follows likewise from the use cases that its steps name, and a goal from its use cases and those of the goals that refine it, at any depth, each counted once, the Journeys among them, and those of a goal that is deferred or rejected, not counted; the use cases of a goal are those that name it as an upstream, and those that name a requirement that has it upstream, itself or through other requirements and rules; one of these that has no progress, as it has no Scenario and writes none, counts as not implemented, so that the goal is `Partly` at most
- an item that is deferred or rejected has no progress, and a Scenario or a use case that is so is not counted; a deferred or a rejected Scenario covers the path that it names all the same
- a use case that no Scenario names, itself or a part of it, not even a deferred or a rejected one, is `Implemented` or `Verified` as it writes it, for the whole of it
- any other use case with no Scenario that counts, and a goal of such use cases alone, has no progress, as nobody has said how far it is
- an item of another kind, such as a rule, a requirement, a grant, or an item of the design, is `Implemented` or `Verified` as it writes it, and has no progress when it writes none, though Scenarios verify it

### Item-BR-3: Under the element that it is a part of

An element of a model is under the element of the same model that it is a part of, a goal under the goal that it refines, and a requirement under the requirement that it refines, from what its files say already, so that none is under two.

- upstreams: [Maxim]
- status: approved

Of each type:

- an entity with an `owner` in its model is under that owner, at any depth, as `OrderLine` under `Order`
- a value object is under the one element that holds it by a field, as `OrderOption` under `OrderLine`, itself not counted; one that two elements of the product hold, or that an element of another model holds, is a part of neither, and is under none
- an entity with no owner, and an element of any other type, such as an enum or a lookup, is under none
- a goal is under the goal that it names as its upstream, at any depth, as `G-1` under `G-7`; the first goal that it names, of several, its main parent in the format; and one that names none, under none, nor is the last of a circle of them, a format error
- a requirement of the product is under the requirement that it names as its upstream, likewise, as `R-2` under `R-10`, whatever else it names; a business rule that it is derived from is not over it

[`Product`]: Product.md
[Item-BR-2]: #item-br-2-how-far-it-is-implemented
[`Item`]: Item.md
[Item-BR-3]: #item-br-3-under-the-element-that-it-is-a-part-of
[`OpenQuestion`]: OpenQuestion.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
