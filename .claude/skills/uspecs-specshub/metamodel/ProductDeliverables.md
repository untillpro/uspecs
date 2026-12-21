# ProductDeliverables

The C2 view of a product, in C4 terms: what the product runs on, and how its parts work together, `deliverables.md` at the root of the product specification, beside `design/`, in the folder of a [ProductSpecification](ProductSpecification.md) of a [SpecificationsHub](SpecificationsHub.md). It is neither the PRD nor the design of a channel: the C1 view, the product with its actors and its external systems, is business, and is in the PRD; the requirements on the architecture, `R-ARCH` of `normative/`, say what the origins of the product impose on what it runs on, and `deliverables.md` what it runs on, neither repeating the other. An overview, then flow diagrams, a section each, then the deliverables that the product runs on, each with what it does for the product.

A flow is an arrow between two deliverables, or between a deliverable and an actor or an external system of the product, named by what it carries, e.g. `orders, menu`, never by a function; it is drawn once, however many use cases pass through it. A diagram groups the flows of one concern, e.g. Ordering or Setup, not of one use case.

A diagram is a Mermaid `flowchart TD`, `LR` only for a chain of four nodes at most; its nodes are defined in `## Deliverables` and in the product, so it carries no links; an edge `A -->|what it carries| B`, a line each, its label three items at most, a longer list ending with `...`. Its nodes take the colours of the layers of ArchiMate, as classes, and no other styling:

- `business`, `classDef business fill:#FFFFB5,color:#333`, a rounded box: an actor, `guest(["TableGuest"]):::business`
- `application`, `classDef application fill:#B5FFFF,color:#333`, a box: a deliverable, `server["ordering-server"]:::application`
- `technology`, `classDef technology fill:#C9E7B7,color:#333`: a store a cylinder, a device or infrastructure a double-edged box, `printer[["Kitchen printer"]]:::technology`
- `external`, `classDef external fill:#B5FFFF,color:#333,stroke-dasharray:5 5`: an external system of the product, `psp["PaymentProvider"]:::external`

## Fields

| Field                     | Written | Meaning                                                                                                                                              |
| ------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `title`                   | title   | `# Deliverables`                                                                                                                                      |
| `overview`                | section | `## Overview`: what the product runs on, and how its deliverables work together, in a few paragraphs                                                 |
| `flows`                   | section | A section each, `## <concern>`, between the overview and the deliverables: a sentence, then one Mermaid `flowchart`                                   |
| `deliverables: Deliverable+` | section | `## Deliverables`, the last: a bullet per deliverable the product runs on, its ID linked to its file, then a colon and what it does for the product, then `; channels:` and the channels of the product it provides, by their IDs, separated by commas, if any |

## Rules

### ProductDeliverables-BR-1: Each node of a flow diagram is a deliverable, an actor, an external system, or a technology

Each node of a flow diagram is a deliverable of `## Deliverables`, by its ID, or an actor or an external system of the product, by its ID, or a node of the class `technology`; a library is in no diagram, as no flow reaches it at run time; each deliverable of `## Deliverables` that is not a library is a node of a diagram at least; a label of an edge names three items at most, then `...`.

- checked_by: tool
- violation: a node `Payments API`, neither a deliverable listed nor an external system of the product; `ordering-kiosk` listed, in no diagram
- fix: the deliverable listed in `## Deliverables`, or the external system added to `actors/`; its flows drawn, or the deliverable removed

### ProductDeliverables-BR-2: The PRD links none of it

No file of the product but `deliverables.md` links it, a deliverable, or a project, as the PRD says what the product does whatever it runs on, as [ProductDesign-BR-1](ProductDesign.md#productdesign-br-1-the-prd-links-no-design) has it for the design; but the `quote` of an open question, which may link the statement of a deliverable that it contradicts, as the quote goes once the question is decided ([BR-23](../rules/BR-23.md), [BR-3](../rules/BR-3.md)).

- checked_by: tool, partly
- violation: a step of a use case that links `deliverables.md`; "the server app saves the order"
- fix: "System saves the order"

### ProductDeliverables-BR-3: Each channel is provided by a deliverable

Each channel of the product is provided by one deliverable of `## Deliverables` at least, which names it after `; channels:` of its line, by its ID, as the use cases name the channels they run on, so that a use case leads to the deliverables that run it, and to the projects that build them; a deliverable that provides no channel of the product, such as a server that only another deliverable calls, names none. Checked when the product has `deliverables.md`.

- checked_by: tool
- violation: `- [ordering-server](...): takes the orders of the tables`, and no line names the channel `TableQR`; `; channels: QRApp`, no channel of the product
- fix: `- [ordering-server](...): takes the orders of the tables; channels: TableQR, PaymentWebhook`
