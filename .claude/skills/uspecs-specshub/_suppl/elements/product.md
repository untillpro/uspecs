# Elements: Product

The product, its actors, channels, variations, and contexts, its requirements, and what it knows. See the [elements](README.md) for how they are compared.

## Product

### Definitions in the industry

- **RUP**: the Vision is "the stakeholders view of the product to be developed, specified in terms of the stakeholders key needs and features". It is the contractual basis for the more detailed requirements
- **Larman**: the Vision holds a problem statement, the key high-level goals and problems of the stakeholders, the user-level goals, a context diagram, and the summary of system features. It points to the Supplementary Specification and the use cases, and does not repeat them
- **Wiegers**: business requirements say why, with business objectives, success metrics, and scope, in a vision and scope document. Its techniques include a vision statement, and scope and exclusions
- **Cockburn**: his requirements outline starts with purpose and scope, and a vision statement is one of the four work products that bind the scope
- **arc42**: section 1, Introduction and Goals, describes "the relevant requirements and the driving forces that software architects and development team must consider"

### Differences with our approach

- **What it holds**
  - Ours: the purpose, background, and benchmarks; no version, which git keeps. Goals, non-goals, actors, and the rest are collections of their own under the Product, and the documents it builds on are ExternalSpecs, see [Origin](base.md#origin)
  - The RUP and Larman: the Vision also holds the key needs and a short list of features; Larman adds a context diagram
  - Wiegers: also success metrics
- **Benchmarks**
  - Ours: a field of their own
  - No source has one. The closest is Larman's information in domains of interest: background on the domain, in the Supplementary Specification

### Caveats

1. The Product is not a SpecificationItem. It has no ID and takes part in no link: a goal is traced to its Origin, not to the purpose
2. A success metric has no field of its own. It is written in the text of a ProductGoal, whose fields are still open (question 30)

## Actor

### Definitions in the industry

- **Cockburn**: an actor is anything with behaviour: a person, an organization, a program, or a machine. A stakeholder has a vested interest in the behaviour of the system, even if they never interact with it
- **Larman**: an actor is anything with behaviour, including the system under discussion when it calls on other systems. The actors and their goals are recorded in an actor-goal list, a section of the Vision. Stakeholders and interests is the list that "suggests and bounds what the system must do"
- **RUP**: the Vision states the key needs of the stakeholders, and the features that answer them
- **Wiegers**: the voice of the user comes from user classes, personas, and product champions
- **Adzic**: use personas, to keep the specification consistent

### Differences with our approach

- **Types**
  - Ours: a Role, an ExternalSystem, or a Timer, by what the actor is
  - Cockburn: primary, supporting, and off-stage actors, by the part they play in a use case. Larman asks whether time is an actor
- **Needs**
  - Ours: the `needs` of a Role, once per product
  - The RUP and Larman: the key needs of the stakeholders, in the Vision. Cockburn and Larman: the interests of each stakeholder, per use case
- **Personas**
  - Ours: a Role is a user class; a persona, an invented representative of one, has no element
  - Wiegers and Adzic: personas next to user classes

### Caveats

1. Needs are not traced. What the product promises for them is in its use cases and requirements
2. Cockburn's off-stage actor, such as a regulator, is an Origin in this model, not an Actor

## Channel

### Definitions in the industry

- **Cockburn**: the channel to the primary actor, and the channels to the secondary actors, as related information of a use case: the medium, such as a browser or a mail system
- **Hospitality and retail**: a sales channel is a way orders reach the business, such as the counter with its POS, a kiosk, a QR code, or a delivery platform

### Differences with our approach

- **Ownership**
  - Ours: only a medium that the product provides: its screens, its console, its API. A device or an app of an ExternalSystem is never a channel
  - Cockburn: any medium, whoever owns it. A sales channel: any way an order comes in, the POS included
- **Whose channel**
  - Ours: one list per use case, the channels it runs on, where its actors act or where it shows its outcome
  - Cockburn: the channel to the primary actor apart from the channels to the secondary actors
- **Its medium**
  - Ours: no kind; the class of its design, `- type:` of its folder in `design/channels/`, says its medium, e.g. `UIChannelDesign`, and a channel with no class for its medium has no design yet, see [Design](design.md#design)
  - The sources: no kind; IFML has a Device among the dimensions of its Context, which configures one user interface, and is no channel of its own

### Caveats

1. Ours is narrower than a sales channel: an order placed at the POS comes through no channel of the product. Mitigation: where the sales channel matters, the ExternalSystem stands as the external channel, next to the channels of the product, e.g. `source` of `orders/Order` is one of `WebShop`, `MobileApp`, or `POS`
2. A use case whose primary actor acts only on an ExternalSystem still names the channels where it shows its outcome, e.g. staff mark an order ready in the warehouse system, and the web shop and the mobile app show it ready
3. The list no longer says which channel the primary actor uses. Mitigation: when the primary actor acts on an ExternalSystem, the step names it, e.g. "Staff mark the order ready in the warehouse system"

## Variation

### Definitions in the industry

- **Product line engineering**: Pohl, Böckle, and van der Linden, Software Product Line Engineering, 2005, model variability apart from the other artefacts, in their orthogonal variability model: a variation point is what varies, a variant is one option of it, and artefact dependencies tie requirements, use cases, and other artefacts to the variants they realize. ISO/IEC 26550, the reference model for product line engineering, uses the same pair. From the book and the standard, not from our notes
- **SysML v2**: a `variation` is a definition or a usage whose members are its `variant`s, and stands for a variation point; a configuration of the system chooses one of them. From the specification, not from our notes
- **Jacobson, Griss, and Jonsson**: Software Reuse, 1997, put variation points into the use cases of a family of systems, where variants attach. From the book, not from our notes
- **Cockburn**: no variation point. His technology and data variations are the different ways of doing one step, such as paying by cash or by card, which hold everywhere

### Differences with our approach

- **What varies**
  - Ours: the product as a whole, along a Variation such as the market, whose variants scope its rules, requirements, Knowledge, use cases, and extensions; nothing is configured or built per variant
  - Product line engineering: a variation point may sit in any artefact, down to the code, and binding its variants derives a product of the line
  - SysML v2: a variation is part of the model of the system, and a configuration chooses its variant
- **Direction of the link**
  - Ours: an item names the variants where it holds, in `applies_in`, and the overview gathers, per variant, the items that hold there
  - Pohl: the variant points at the artefacts that realize it
- **Groups and regions**
  - Ours: a group names the variants that items scope together, and a region nested under a variant holds what holds in it
  - Pohl: dependencies between variants, such as requires and excludes, and alternative choices with their multiplicity; no named set of variants, and no nesting
- **Cockburn's variations**
  - Ours: a different way of doing a step everywhere is an extension, or the words of the step; a Variation is where the product behaves differently
  - Cockburn: the technology and data variations list of a use case

### Caveats

1. The only variation so far is the market. A plan or an edition, which the client chooses rather than where the product is sold, would loosen [Variation-BR-3](../../metamodel/Variation.md#variation-br-3-a-variant-is-decided-by-law-or-by-market-never-by-a-venue), and may need a type of its own
2. "Variant" means a whole configured product in some product lines, e.g. "the Austrian variant of the product"; ours is one value of a Variation, as in the orthogonal variability model
3. An item that holds everywhere but in some variants has no form of its own. Mitigation: the general behaviour is written for everywhere, and the items scoped to those variants, or the extensions that name them, restrict it

## Context

### Definitions in the industry

- **Evans**: a bounded context is "A description of a boundary (typically a subsystem, or the work of a particular team) within which a particular model is defined and applicable", and each one has a ubiquitous language of its own. From the [DDD Community glossary](https://dddcommunity.org/?p=69), which excerpts his book, not from our notes
- **Larman**: one Domain Model, the concepts of the domain, and one Glossary for the whole system
- **RUP**: one Glossary, the important terms of the project
- **Cockburn**: the design scope, an enterprise, a system, or a subsystem, is the boundary of the system under discussion in each use case

### Differences with our approach

- **Boundaries inside the product**
  - Ours: the product is split into contexts, each with its own ModelElements and use cases, and a term means one thing inside a context
  - Larman and the RUP: one model and one glossary for the whole system. Cockburn: a scope per use case, at the boundary of the system, not of a model inside it
- **Relations between contexts**
  - Ours: a context refers to an element of another only by its qualified ID, and only when the other exposes it; a goal that changes state in several contexts is a Journey; the context map is derived from what each context exposes, in two graphs, the exposed entities and the Conformist value types, with the arrows of a foundation context, which more than 4 other contexts link, in diagrams of its own
  - Evans: a context map, with relationships such as a published language or an anti-corruption layer. From the book, not from our notes
  - Context Mapper: a relationship between two contexts, `[U,OHS,PL]->[D,CF]`, with the `exposedAggregates` of the upstream, after which `exposes` is named; [DDD Crew](https://github.com/ddd-crew/context-mapping) names mutually dependent contexts among its team relationships
- **Who owns the data**
  - Ours: `system_of_record`, this context or an external system such as the POS
  - No source in our notes has such a field

### Caveats

1. "Context" means the surroundings of the system elsewhere: arc42's Context and Scope delimits the system "from all its communication partners", and the context diagrams of Wiegers and Larman show the system among its users and other systems. Our Context is a boundary inside the product
2. Splitting or merging contexts moves use cases between them and can turn a use case into a Journey, or back, see caveat 6 under [Use Case](use-cases.md#use-case)

## VerificationCase

### Definitions in the industry

- **SysML 2.0**: "A verification case definition is a kind of case definition whose result is a verdict on whether the subject of the case satisfies certain requirements." The method is one of inspect, analyze, demo, or test
  - The subject is "the system or other entity that is being evaluated", "often referred to as the "unit under test" or "unit under verification""
- **SysML 1.7**: a test case or another model element verifies a requirement, by "any of the standard verification methods for inspection, analysis, demonstration, or test"
- **RUP**: test designers identify test cases from the flow of events of a use case

### Differences with our approach

- **The means**
  - Ours: a VerificationCase, a Scenario; an item that no Scenario verifies writes how far it is itself
  - SysML 2.0: a verification case. SysML 1.7: a test case or another model element
- **Methods**
  - Ours: one type of item, a Scenario, the method test; the three others leave no item, only the `progress` that the item checked writes, with who checked, when, and how in the commit that writes it
  - SysML, ISO 29148, and Wiegers: four methods, inspection, analysis, demonstration, and test, each of its own
- **Subject**
  - Ours: not written per case: a Context or the Product for a Scenario
  - SysML 2.0: an explicit parameter of every verification case

## Requirements on the architecture and the UI and UX

### Definitions in the industry

- **Wiegers**: a constraint is "a restriction that is imposed on the choices available to the developer for the design and construction of a product", and a kind of requirement
- **Larman**: "Constraints are not behaviors, but some other kind of restriction on the design or project. They are also requirements"; usability, with human factors, help, and documentation, is a kind of requirement in FURPS+, written in the Supplementary Specification
- **RUP**: a design requirement, "often called a design constraint", is one kind of requirement; the Supplementary Specifications hold the quality attributes, usability among them
- **arc42**: architecture constraints, a section of their own, divided into technical constraints, organizational and political constraints, and conventions
- **Cockburn**: use cases do not hold the design of the user interface. UI requirements are one of the spokes around the use cases
- **Adzic**: low-fidelity prototypes of a user interface can illustrate non-functional requirements, and the interaction is specified at a higher level, such as "logging in"

### Differences with our approach

- **Type**
  - Ours: a ProductRequirement, in the group Architecture or UI and UX of `normative/README.md`, in the series `R-ARCH` or `R-UX`, which a step cites; no type of constraint, which comes when a project needs one, e.g. for a constraint on the project rather than the product
  - Wiegers, Larman, the RUP, and arc42: a constraint, a kind of requirement, kept apart from the functional and the quality requirements
- **Wording**
  - Ours: what the product does or is, and a restriction only where its source states one, Requirement-BR-4
  - Wiegers and arc42: a restriction on the choices of the developer
- **Verification**
  - Ours: mostly a check by inspection, analysis, or demonstration, after which the requirement writes `progress: verified`; what can be measured has an NFR Scenario
  - Adzic: examples and prototypes

### Caveats

1. "Constraint" names how a requirement is worded, as a restriction, rather than what it is about; the group and the series name what it is about

## Knowledge

### Definitions in the industry

- **Larman**: the Supplementary Specification holds information in domains of interest: background on the domain, written or pointed to by an expert
- **Wiegers**: his use case template has Assumptions, conditions assumed to hold, see [Wiegers](use-cases.md#wiegers) under Use Case

### Differences with our approach

- **Facts and assumptions**
  - Ours: one item, whose status says whether it is assumed, confirmed, or refuted
  - Wiegers: assumptions only, per use case. Larman: background on the domain, written or pointed to by an expert, with no status
- **Links**
  - Ours: it applies at the behaviours and requirements that rely on it, so a refuted item leads to what must be revised
  - Larman and Wiegers: no links
- **Grouping**
  - Ours: in `knowledge/`, apart from the business rules and the requirements, by topic, at product level only, after Jackson and Zave, who keep domain knowledge, what holds in the world, apart from the requirements, what is wanted of it
  - Larman: a part of the Supplementary Specification. Wiegers and ISO 29148: a section of their own for assumptions and dependencies

### Caveats

1. A Knowledge item is not a requirement: nothing in the product verifies it, and its status is set by whoever confirms it, such as the POS team or the payment provider
2. "Knowledge base" often means a help library for the users of a product. Here it holds what the specification relies on
