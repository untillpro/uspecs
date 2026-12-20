# Subsystem

A part of a [ProjectSpecification](ProjectSpecification.md), recursive: it lists its components, its subsystems, and how they interact, its flows, the C3 view of C4 for its part; the root subsystem of a project is its [Architecture](Architecture.md), in the file of the project. Not the [System](System.md), the product as the actor of a step.

An index, brief, for whoever develops the project: a line per component and per subsystem, its name, its path, and what it does, in about fifteen words; how it works is in the code and its docs. A part whose code holds two or more parts with responsibilities of their own is a subsystem, not a component (Subsystem-BR-7). A subsystem is a file, `subsystems/<ID>.md` of the folder of the project, its ID in kebab-case, with its components and its flows, and the line of its parent links it ([Subsystem-BR-9](#subsystem-br-9-a-subsystem-is-a-file)); a part with no parts of its own is a component.

A component is a [SubsystemComponent](SubsystemComponent.md), a component of the code, as in C4, a line of `## Components`, never a file; not the [InteractionDesignComponent](InteractionDesignComponent.md) of a design system.

## Fields

| Field                    | Written | Meaning                                                                                                                                               |
| ------------------------ | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`                   | title   | Its name, e.g. `# Payments`                                                                                                                           |
| `description`            | description | What it does, in a sentence or two                                                                                                                |
| `path`                   | bullet  | Its folder, from the root of the project, in backticks, in the scope of the project                                                                   |
| `components: SubsystemComponent*` | section | `## Components`: a bullet per component, a [SubsystemComponent](SubsystemComponent.md): its name, its paths in backticks, from the root of the project, then a colon and what it does, e.g. ``- Orders, `orders/`: takes an order and keeps its lines`` |
| `subsystems: Subsystem*` | section | `## Subsystems`: a bullet per subsystem in the same form, its name linked to its file, `subsystems/<ID>.md` ([Subsystem-BR-9](#subsystem-br-9-a-subsystem-is-a-file)) |
| `flows` (optional)       | section | `## Flows`: its interaction principle, then one Mermaid `flowchart TD`, see below; required with two parts or more                                   |

## Flows

`## Flows` describes how the parts of a project or a subsystem interact. It opens with its interaction principle, one or two sentences that hold for every interaction between its parts, drawn or not, e.g. "Modules never call each other: a step calls an extension point, and the extensions declared on it run". A Mermaid `flowchart TD` follows, an arrow per interaction from the sender to the receiver, labelled by what is sent, and by how it is sent where that is not evident, e.g. `async`, `by QName`, `off the UI thread`. The diagram is representative, not exhaustive: it shows the interactions that a reader needs to find their way, and the code is authoritative for the rest; nothing may be inferred from the absence of an arrow, except what the principle states.

A project or a subsystem with two parts or more, its components and its subsystems together, has `## Flows`. The nodes of the diagram are defined above it, so it carries no links and no descriptions.

- `flowchart TD`, top down; `LR` only for a chain of four nodes at most
- A node is a component or a subsystem of the file, several in one node, their names joined by commas, when they do the same; or a neighbour: a component or a subsystem of a subsystem above it, its parent or one up to the file of the project, a project or an external system of `## Uses` of the project; or a store, a device, or an actor
- Every component and subsystem of the file is a node of one of its diagrams, and every node has an edge at least
- One arrow per direction between two nodes, its label what is sent that way
- A foundation part, with arrows to more than 4 other parts of the file and to more than a third of them, has a diagram of its own, `### <name>` under `## Flows`, which takes its arrows out of the main diagram
- An edge `A -->|what is sent| B`, a line each, from the sender to the receiver, labelled by what is sent, a message, a command, an event, or data, by its name in the code where it has one; a label names three items at most, and a longer list ends with `...`, e.g. `onOrderPlaced, onBillClosed, onShiftReport, ...`, a sample, never the full list
- No subgraphs and no styling, but the notation of the C3 view:
  - Code, the components and the subsystems: a plain box, `orders["Orders"]`
  - Technology, in the green of the technology layer of ArchiMate, `classDef technology fill:#C9E7B7,color:#333`: a store a cylinder, `db[("SQLite")]:::technology`, a device or infrastructure a double-edged box, `printer[["Printer"]]:::technology`
  - An actor: a rounded box, `staff(["Staff"])`

## Rules

### Subsystem-BR-1: A flow lives in the smallest subsystem that holds both its ends

A flow between two parts is drawn in the subsystem that holds both, the deepest such, never in its parent too. A flow that crosses the border of a subsystem is drawn at both levels: in the parent, to or from the subsystem as one node; in the subsystem, to or from its part that sends or receives it, the other end a neighbour.

- checked_by: agent
- violation: the flow between the renderers and the drivers of Printing drawn in the root of the project; the Server sends shares to Payments in the root, and Payments does not draw the Server
- fix: the first drawn in Printing alone; the Server a neighbour in Payments, its arrow to Bill, the part that takes the shares

### Subsystem-BR-2: Its nodes are defined above it

Each node of the diagrams of a file is a component or a subsystem of the file, or of a subsystem above it, its parent and up to the file of the project, a project or an external system of `## Uses` of the project, a technology node, or an actor; each component and subsystem of the file is a node of one of its diagrams, and each node has an edge at least; two nodes have one arrow per direction at most, its label what is sent that way; a label of an edge names three items at most, and `...` after them.

- checked_by: tool
- violation: a node `Cache` that the file does not list; a component `Audit` with no node; a node `Kitchen` with no edge; two arrows from the Window to the Hub, `the folder` and `the text searched`; an edge `onOrderPlaced, onBillClosed, onShiftReport, onRefund`
- fix: `Cache` listed under `## Components`, or the node removed; a node for `Audit`; an edge of what `Kitchen` sends or receives; one arrow, `the folder, the text searched`; `onOrderPlaced, onBillClosed, onShiftReport, ...`

### Subsystem-BR-3: Its index says only what a search would not find

The index is for whoever develops the project, an agent first, and each line of it can drift, so a line earns its place only when one search of the code would not give it: how the parts are wired, where a part is, a command or a rule that is not obvious, a trap. No list that a search or a folder reproduces, no line numbers, no counts, no versions but in the files that hold them; a component whose name and folder say what it does is listed all the same, as the components cover the scope ([ProjectSpecification-BR-6](ProjectSpecification.md#projectspecification-br-6-its-components-cover-its-scope)), in a short line.

- checked_by: agent
- violation: the screens of a folder listed one by one; `orders.go:120-180`; "85 steps"
- fix: the folder named once; the file and the function; no count

### Subsystem-BR-4: Parts that interact have flows

A project or a subsystem with two parts or more, its components and its subsystems together, has `## Flows`.

- checked_by: tool
- violation: a project with the components Server, Tabs, and Kitchen, and no `## Flows`
- fix: `## Flows`, with its principle and a diagram in which each of the three has an edge

### Subsystem-BR-5: The flows state their principle

`## Flows` opens with the principle that governs the interactions of its parts, including what never happens, so that an interaction not drawn is either covered by the principle or found in the code.

- checked_by: agent
- violation: `## Flows` that opens with the diagram; a principle "The parts work together"
- fix: "The Server alone takes the calls from outside; the other parts never call each other but through the Tabs"

### Subsystem-BR-6: An arrow is an interaction of the code

Each arrow matches an interaction in the code, from the sender to the receiver, labelled by what is sent, a message, a command, an event, or data, by its name in the code where it has one.

- checked_by: agent
- violation: an arrow `tabs -->|handleOrder| kitchen`, the name of a function; an arrow from the Kitchen to the Tabs, when the Tabs call the Kitchen; an arrow between two parts that never interact
- fix: `tabs -->|OrderPlaced| kitchen`, the event that the Tabs send; the arrow from the Tabs to the Kitchen; the arrow removed

### Subsystem-BR-7: A part with parts of its own is a subsystem

A part whose code holds two or more parts with responsibilities of their own, that a developer needs to tell apart to find their way, is a subsystem, not a component; a component is one unit of code with one responsibility behind one entry point, such as a module or a class with its helpers. A subsystem is always a file ([Subsystem-BR-9](#subsystem-br-9-a-subsystem-is-a-file)).

- checked_by: agent
- violation: a component App, `src/app/`, that holds the window, the tree, the pages, and the menus
- fix: the subsystem App, `subsystems/app.md`, with its parts and its flows

### Subsystem-BR-8: A foundation part has a diagram of its own

A part with arrows to more than 4 other parts of its file, and to more than a third of them, is a foundation part, a hub that the others go through, as a foundation context of the overview is; its arrows, to the parts and to the neighbours, leave the main diagram for a diagram of its own, `### <name>` under `## Flows`, after the main one: a sentence on what it is to the other parts, then its `flowchart TD`; the lead of the main diagram names the foundation parts. An arrow between two foundation parts is in the diagram of one of them; a diagram under `### ` is of a foundation part alone. A file may have several; more than two say that its parts are better grouped into subsystems ([Subsystem-BR-7](#subsystem-br-7-a-part-with-parts-of-its-own-is-a-subsystem)).

- checked_by: tool
- violation: the Window of the App, with arrows to its seven other parts, drawn in the main diagram
- fix: `### Window` under `## Flows`, with the arrows of the Window, and the main diagram without them

### Subsystem-BR-9: A subsystem is a file

Every subsystem is a file, `subsystems/<ID>.md` of the folder of the project, with its parts, two at least, in `## Components` and `## Subsystems`, and `## Flows`, how they interact, and the line of its parent in `## Subsystems` links it; a part with no parts of its own is a component, in `## Components`, as [Subsystem-BR-7](#subsystem-br-7-a-part-with-parts-of-its-own-is-a-subsystem) says.

- checked_by: tool
- violation: ``- Fiscal, `fiscal/`: the receipts of each country`` in `## Subsystems`, linked to no file
- fix: `subsystems/fiscal.md` with its components and its flows, and the name Fiscal of the line linked to it; or the line moved to `## Components` when it has no parts of its own

### Subsystem-BR-10: The name of a part is unique in its project

No two components or subsystems of a project have the same name, case aside, in whatever subsystems they are, as a diagram, a link, and a page name a part by its name alone. The name says what the part does, and its path where its code is, so two folders of the code may have one name, and their parts do not. The name of a subsystem is the title of its file, the same on the line of its parent.

- checked_by: tool
- violation: ``- Retry, `orders/retry/`: sends an order again`` in the subsystem Orders, and ``- Retry, `payments/retry/`: charges again`` in the subsystem Payments
- fix: ``- Charge retry, `payments/retry/`: charges again``, its folder as it is, and its name in the diagrams changed too, its nodes, those of the files under it too, and the heading `### <name>` of a foundation part; for a subsystem, the title of its file as well
