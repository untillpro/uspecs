# Subsystem

A part of a [ProjectSpecification](ProjectSpecification.md), recursive: it lists its components, its subsystems, and the flows between them, the C3 view of C4 for its part; the project itself is the root subsystem, with the fields of a project on top. Not the [System](System.md), the product as the actor of a step.

An index, brief, for whoever develops the project: a line per component and per subsystem, its name, its path, and what it does, in about fifteen words; how it works is in the code and its docs. A subsystem is a line of its parent until it has subsystems or flows of its own; then it is a file, `subsystems/<ID>.md` of the folder of the project, its ID in kebab-case, and the line of its parent links it.

A component is a component of the code, as in C4, a line of `## Components`, never a file; not the [InteractionDesignComponent](InteractionDesignComponent.md) of a design system.

## Fields

| Field                    | Written | Meaning                                                                                                                                               |
| ------------------------ | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`                   | title   | Its name, e.g. `# Payments`                                                                                                                           |
| `description`            | description | What it does, in a sentence or two                                                                                                                |
| `path`                   | bullet  | Its folder, from the root of the project, in backticks, in the scope of the project                                                                   |
| `components`             | section | `## Components`: a bullet per component: its name, its paths in backticks, from the root of the project, then a colon and what it does, e.g. ``- Orders, `orders/`: takes an order and keeps its lines`` |
| `subsystems: Subsystem*` | section | `## Subsystems`: a bullet per subsystem in the same form, its name linked to its file once it has one                                                  |
| `flows` (optional)       | section | `## Flows`: an optional sentence, then one Mermaid `flowchart TD`, see below                                                                          |

## Flows

A diagram shows flows alone: its nodes are defined above it, so it carries no links and no descriptions.

- `flowchart TD`, top down; `LR` only for a chain of four nodes at most
- A node is a component or a subsystem of the file, several in one node, their names joined by commas, when they do the same; or a neighbour: a component or a subsystem of its parent, a project or an external system of `## Uses` of the project; or a store, a device, or an actor
- An edge `A -->|what it carries| B`, a line each, named by what it carries, never by a function; a label names three items at most, and a longer list ends with `...`, e.g. `onOrderPlaced, onBillClosed, onShiftReport, ...`, a sample, never the full list
- No subgraphs and no styling, but the notation of the C3 view:
  - Code, the components and the subsystems: a plain box, `orders["Orders"]`
  - Technology, in the green of the technology layer of ArchiMate, `classDef technology fill:#C9E7B7,color:#333`: a store a cylinder, `db[("SQLite")]:::technology`, a device or infrastructure a double-edged box, `printer[["Printer"]]:::technology`
  - An actor: a rounded box, `staff(["Staff"])`

## Rules

### Subsystem-BR-1: A flow lives in the smallest subsystem that holds both its ends

A flow between two parts is drawn in the subsystem that holds both, the deepest such, never in its parent too; a flow to a neighbour is drawn in the subsystem whose component it starts or ends at.

- checked_by: agent
- violation: the flow between the renderers and the drivers of Printing drawn in the root of the project
- fix: drawn in Printing alone

### Subsystem-BR-2: Its nodes are defined above it

Each node of the diagram of a file is a component or a subsystem of the file or of its parent, a project or an external system of `## Uses` of the project, a technology node, or an actor; each component and subsystem of the file is a node of its diagram, if it has one; a label of an edge names three items at most, and `...` after them.

- checked_by: tool
- violation: a node `Cache` that the file does not list; an edge `onOrderPlaced, onBillClosed, onShiftReport, onRefund`
- fix: `Cache` listed under `## Components`, or the node removed; `onOrderPlaced, onBillClosed, onShiftReport, ...`

### Subsystem-BR-3: Only what a search would not find

The index is for whoever develops the project, an agent first, and each line of it can drift, so a line earns its place only when one search of the code would not give it: how the parts are wired, where a part is, a command or a rule that is not obvious, a trap. No list that a search or a folder reproduces, no line numbers, no counts, no versions but in the files that hold them; a component whose name and folder say what it does is not listed.

- checked_by: agent
- violation: the screens of a folder listed one by one; `orders.go:120-180`; "85 steps"
- fix: the folder named once; the file and the function; no count
