# Elements: Hub

The hub that holds products: the hub itself, the deliverables, the projects with their subsystems and issues, and the rule sets of the Library. See the [elements](README.md) for how they are compared.

## SpecificationsHub

### Definitions in the industry

- **arc42**: one documentation per system; a constraint may go beyond one system and hold for a whole organization, and is written in the documentation of each system it holds for
- **RUP**: the requirements artifacts of one project
- None of the sources read has a collection of the specifications of several products, what they run on, and the projects that build them

### Differences with our approach

- **What it holds**
  - Ours: the products, the deliverables they run on, the projects that build them, and the Library of what they share, in one folder, the root of the hub
  - arc42: one system. The RUP: one project
- **What is shared**
  - Ours: rule sets and design systems in the Library, each named by the products or the projects that take it, `default` holding for all
  - arc42: the cross-cutting concepts of one system, in one place of its documentation; what holds for a whole organization is repeated in each

### Caveats

1. A hub is a unit of keeping specifications together, not of architecture: two products of one hub share nothing but the format, unless they name the same rule set or design system
2. The name of a hub keys the counters of the IDs of its products and rule sets: a hub renamed starts new counters, and only the highest number in the checkout keeps it from giving an ID again

## Deliverable

### Definitions in the industry

- **arc42**: the Deployment View: the technical infrastructure that executes the system, its environments, computers, channels, and network topology, and the mapping of the building blocks to that infrastructure
- **SysML**: allocation maps software to hardware, and logical elements to physical ones; a relation, not an element

### Differences with our approach

- **What it is**
  - Ours: what is delivered and runs or is installed, with its kind, how it is delivered, the projects it is built from, and the project that builds and releases it; the product says which of its channels each provides
  - arc42: the infrastructure, and which building block runs where. SysML: a mapping between two models
- **Environments**
  - Ours: none
  - arc42: every relevant environment, such as development, test, and production
- **Direction**
  - Ours: a product says what it runs on in `deliverables.md`, and a deliverable which projects build it
  - arc42: each building block is mapped to the nodes that run it

### Caveats

1. Where a deliverable runs, its environments and its network, is not modelled. Mitigation: the docs of the project that builds and releases it, its `built_by`, e.g. a DevOps project
2. A product names its deliverables, not the projects behind them: which project implements a use case is reached through its channels, the deliverables that provide them, and their `built_from`

## ProjectSpecification and Subsystem

### Definitions in the industry

- **arc42**: the Building Block View, "mandatory for every architecture documentation": the static decomposition of the system into a hierarchy of white boxes and black boxes; a black box has its purpose, its interfaces, and optionally its location in the files and its open issues; the Runtime View: how the building blocks execute important use cases, start-up, and errors, as scenarios
- **SysML**: a Block is a modular unit of structure, such as a system or a component

### Differences with our approach

- **Its unit**
  - Ours: one software project, by its root and its scope in a repository, a repository holding several
  - arc42: the system, whatever its repositories
- **Its levels**
  - Ours: the Architecture of the project is the root subsystem; every subsystem is a file of its own, with its components and its flows
  - arc42: level 1 is the white box of the system, and each level opens some black boxes of the one above
- **What a part says**
  - Ours: its name, its paths, and what it does, and only what one search of the code would not give
  - arc42: its purpose and interfaces, and the motivation of each decomposition
- **Interfaces**
  - Ours: `## Exposes` and `## Uses`, of the project as a whole
  - arc42: those of each black box
- **Its behaviour**
  - Ours: flows, how the parts interact, in each project and subsystem with two parts or more: a principle that holds for every interaction, then a Mermaid diagram of the interactions a reader needs, from sender to receiver, representative, not exhaustive
  - arc42: scenarios at run time, chosen for their architectural relevance
- **Checks**
  - Ours: `## Requires`, `## Commands`, and `## Checks`, which `uspecs.py check-code` runs for every change
  - The sources: documentation alone, nothing run

### Caveats

1. No architecture decisions: arc42 has a section for them. Mitigation: a decision that binds later changes is a rule of the project, in `code-rules/`; its reasons go in the docs of the code
2. A project does not say which requirements of a product it fulfils, as a level links only the one under it; arc42 has it optional, "Fulfilled requirements". Mitigation: the channels of a use case, the deliverables that provide them, and their `built_from`
3. A line can drift from the code; the checker finds a path that no longer exists only when the code is mounted

## Issue

### Definitions in the industry

- **arc42**: Risks and Technical Debts, a list in order of priority, each with its measures to minimize, mitigate, or avoid the risk, or to reduce the debt; a black box may list its open issues
- **Cockburn** and **Larman**: open issues, as related information of a use case

### Differences with our approach

- **Its form**
  - Ours: a file of `issues/` each, numbered, `I-4.md`, with its fields in an alert coloured by its severity: who fixes it, its path, its subsystem, its consequence, and its fix
  - arc42: one list for the system, with measures
- **Order**
  - Ours: none
  - arc42: by priority

### Caveats

1. No priority. Mitigation: the tracker of the team, if any, orders them
2. An issue fixed is removed, file and line; only the history of the repository keeps it

## RuleSet and AgentRule

### Definitions in the industry

- **arc42**: Architecture Constraints, technical, organizational, and conventions, such as programming or naming guidelines; some hold for a whole organization. Cross-cutting Concepts: practices, patterns, and rules that concern several building blocks, written in one place
- **RUP**: an implementation requirement constrains the coding or construction, such as required standards and languages
- **Larman**: constraints on the design and the implementation, such as "must run on Linux"; early design decisions deserve suspicion

### Differences with our approach

- **Who reads it**
  - Ours: an agent first: each rule says when it applies, a violation, and its fix
  - The sources: people
- **Where it is**
  - Ours: rule sets in the Library of the hub, named by each product or project that takes them, `default` holding for all; the rules of one project in its own `code-rules/`
  - arc42: in the documentation of each system. The RUP and Larman: in the Supplementary Specification, as requirements
- **Requirement or rule**
  - Ours: a rule says how the team builds and specifies, and is no requirement; what the product needs of its architecture is a ProductRequirement, `R-ARCH`
  - The RUP and Larman: a constraint on the implementation is a requirement

### Caveats

1. Whether a rule was followed is judged by the agent and the review; a check of the project finds only what a tool finds
2. A rule that a product needs, such as where its data is kept, belongs to the product as a requirement, not to a code rule set; a choice of the team stays a rule
