# Item

An item of a product, of any kind of the format, such as a goal, an actor, an entity, a use case, a path, a step, or a Scenario, with its ID, its name, and its status as the files of the product write them.

- status: approved
- type: Entity
- identity: its product and its qualified ID, e.g. `shop:UC-3` or `shop:payment/Payment`, its key in the tabs, the stars, the worksets, and `--open`, which takes it by its hub too, e.g. `shop/shop:UC-3`, as the counters of the IDs name the product, and refuses the name of another hub
- owner: [`Product`]
- fields:
  - status: one of `Proposed`, `Approved`, `Deferred`, `Rejected`, as its file writes it; for a path or a step, that of its use case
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

[`Product`]: Product.md
[`Item`]: Item.md
[`OpenQuestion`]: OpenQuestion.md
[USPECSUI]: ../../../origins/USPECSUI.md
