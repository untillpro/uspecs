# The model, for people

Written by `check.py --skill --fix` from the files of [the model](../model/README.md): the structure of a specification, what each element extends, the links of Tracing, and the fields that hold other elements. The agent reads the files of the model, not this page.

## Structure

The Product and what it holds, from the fields of the model written `folder`, `section` or `list`; an abstract element has its types in parentheses.

- [Product](../model/Product.md)
  - origins: [Origin](../model/Origin.md)* (ExternalSpec, Stakeholder)
  - goals: [Goal](../model/Goal.md)* (ProductGoal, ProductNonGoal)
  - actors: [Actor](../model/Actor.md)* (ExternalSystem, Role, RoleGroup, System)
  - channels: [Channel](../model/Channel.md)*
  - variations: [Variation](../model/Variation.md)*
  - model: [Model](../model/Model.md) (optional)
    - elements: [ModelElement](../model/ModelElement.md)* (Entity, EntityGroup, Enum, Lookup, SimpleType, ValueObject)
      - rules: [BusinessRule](../model/BusinessRule.md)*
    - model: [Model](../model/Model.md)*, nested
  - normative: [Normative](../model/Normative.md) (optional)
    - rules: [BusinessRule](../model/BusinessRule.md)*
    - requirements: [ProductRequirement](../model/ProductRequirement.md)*
    - access_rules: [AccessRule](../model/AccessRule.md)*
      - grants: [Grant](../model/Grant.md)+
    - knowledge: [Knowledge](../model/Knowledge.md)*
    - normative: [Normative](../model/Normative.md)*, nested
  - constraints: [Constraint](../model/Constraint.md) (optional)
    - architecture: [ArchitectureConstraint](../model/ArchitectureConstraint.md)*
    - ui_ux: [UIUXConstraint](../model/UIUXConstraint.md)*
    - constraints: [Constraint](../model/Constraint.md)*, nested
  - journeys: [UseCase](../model/UseCase.md)*
    - paths: [Path](../model/Path.md)+
      - steps: [Step](../model/Step.md)+ (ActionStep, ReferenceStep)
    - requirements: [UCRequirement](../model/UCRequirement.md)*
  - contexts: [Context](../model/Context.md)*
    - model: [ModelElement](../model/ModelElement.md)* (Entity, EntityGroup, Enum, Lookup, SimpleType, ValueObject)
      - rules: [BusinessRule](../model/BusinessRule.md)*
    - uc: [UseCase](../model/UseCase.md)*
      - paths: [Path](../model/Path.md)+
        - steps: [Step](../model/Step.md)+ (ActionStep, ReferenceStep)
      - requirements: [UCRequirement](../model/UCRequirement.md)*
    - verification: [Scenario](../model/Scenario.md)*
  - verification: [Verification](../model/Verification.md) (optional)
    - scenarios: [Scenario](../model/Scenario.md)*
    - reviews: [Review](../model/Review.md)*
    - verification: [Verification](../model/Verification.md)*, nested
  - design: [Design](../model/Design.md) (optional)
    - ds: [DesignSystem](../model/DesignSystem.md) (optional)
      - components: [Component](../model/Component.md)*
    - channels: [ChannelDesign](../model/ChannelDesign.md)* (UIDesign)

## Foundation

The elements that the others extend, with the fields they add:

```mermaid
classDiagram
  class SpecificationItem {
    id
    name?
    description?
    status: ItemStatus
  }
  class TraceableItem {
    upstreams: Upstream[]
  }
  class Actor {
    type
    applies_in?
  }
  class ModelElement {
    type
    rules: BusinessRule[]
  }
  class Origin {
    type
  }
  class Requirement {
    applies_in?
  }
  SpecificationItem <|-- LanguageItem
  SpecificationItem <|-- TraceableItem
  LanguageItem <|-- Actor
  LanguageItem <|-- ModelElement
  TraceableItem <|-- DesignItem
  TraceableItem <|-- Goal
  TraceableItem <|-- Origin
  TraceableItem <|-- Requirement
  TraceableItem <|-- Step
  TraceableItem <|-- VerificationCase
  TraceableItem *-- "*" Upstream : upstreams
  ModelElement *-- "*" BusinessRule : rules
  note for SpecificationItem "qualified_id derived"
  note for Origin "no upstreams"
  note for Step "status from its use case"
```

- [SpecificationItem](../model/SpecificationItem.md): An item of the product specification.
- [LanguageItem](../model/LanguageItem.md): A SpecificationItem of the ubiquitous language, which TraceableItems name, but which has no links of its own: an Actor, a ModelElement, a Context, a Channel, or a Variation.
- [TraceableItem](../model/TraceableItem.md): A SpecificationItem that takes part in links, e.g. a ProductRequirement or a Path.
- [Actor](../model/Actor.md): Someone or something that acts in a step of a use case.
- [ModelElement](../model/ModelElement.md): A term of the language of a context, or of the Model of the product: what use cases act on.
- [DesignItem](../model/DesignItem.md): An item of the design of the product, which says how one of its channels works, apart from what the product does: a Shell, an InteractionContext, or a Component.
- [Goal](../model/Goal.md): What the product is for, or is not for: a ProductGoal or a ProductNonGoal.
- [Origin](../model/Origin.md): Who or what a TraceableItem comes from: a Stakeholder or an ExternalSpec.
- [Requirement](../model/Requirement.md): A "shall" statement, narrower than Wiegers' usage, functional or non-functional.
- [Step](../model/Step.md): One line of a path.
- [VerificationCase](../model/VerificationCase.md): The means of verification; its result is a `Verdict`, `pass` or `fail`.

## Tracing

A copy of the graph of [TraceableItem-BR-2](../model/TraceableItem.md#traceableitem-br-2-links-follow-tracing), the links allowed: an arrow joins the type of an upstream to the type of its item, and its label is the type of the link.

```mermaid
graph TD
  subgraph Origin
    Stakeholder
    ExternalSpec
  end

  subgraph Goal
    ProductGoal
    ProductNonGoal
  end

  subgraph Normative
    BusinessRule
    subgraph Requirement
      ProductRequirement
      UCRequirement
    end
    AccessRule
    Grant
    Knowledge
  end

  subgraph Constraint
    ArchitectureConstraint
    UIUXConstraint
  end

  subgraph Behavior
    UC
    Path
    subgraph Step
      ActionStep
      ReferenceStep
    end
  end

  subgraph VerificationCase
    Scenario
    Review
  end

  subgraph DesignItem
    Shell
    InteractionContext
    Component
  end

  Origin -->|sources| ProductGoal
  Origin -->|sources| ProductNonGoal
  Origin -->|sources| BusinessRule
  Origin -->|sources| Requirement
  Origin -->|sources| AccessRule
  Origin -->|sources| ArchitectureConstraint
  Origin -->|sources| UIUXConstraint
  Origin -->|sources| Knowledge
  Origin -->|requests| UC
  Origin -->|sources| DesignItem

  ProductGoal -->|derives| ProductRequirement
  ProductGoal -->|derives| UC
  BusinessRule -->|derives| Requirement

  ProductRequirement -->|refined by| ProductRequirement
  ProductRequirement -->|refined by| UCRequirement

  ReferenceStep -->|references| UC
  ActionStep -->|supported by| InteractionContext

  Normative -->|applies at| UC
  Normative -->|applies at| Path
  Normative -->|applies at| ActionStep
  Knowledge -->|applies at| Requirement

  Requirement -->|verified by| VerificationCase
  Grant -->|verified by| VerificationCase
  ArchitectureConstraint -->|verified by| Review
  UIUXConstraint -->|verified by| Review
  Path -->|verified by| VerificationCase
  ActionStep -->|verified by| Scenario
```

## Traceable

```mermaid
classDiagram
  SpecificationItem <|-- TraceableItem
  TraceableItem <|-- AccessRule
  TraceableItem <|-- ArchitectureConstraint
  TraceableItem <|-- BusinessRule
  TraceableItem <|-- DesignItem
  TraceableItem <|-- Goal
  TraceableItem <|-- Grant
  TraceableItem <|-- Knowledge
  TraceableItem <|-- Origin
  TraceableItem <|-- Path
  TraceableItem <|-- Requirement
  TraceableItem <|-- Step
  TraceableItem <|-- UIUXConstraint
  TraceableItem <|-- UseCase
  TraceableItem <|-- VerificationCase
  DesignItem <|-- Component
  DesignItem <|-- InteractionContext
  DesignItem <|-- Shell
  Goal <|-- ProductGoal
  Goal <|-- ProductNonGoal
  Origin <|-- ExternalSpec
  Origin <|-- Stakeholder
  Requirement <|-- ProductRequirement
  Requirement <|-- UCRequirement
  Step <|-- ActionStep
  Step <|-- ReferenceStep
  VerificationCase <|-- Review
  VerificationCase <|-- Scenario
  class Behavior
  <<interface>> Behavior
  Behavior <|.. UseCase
  Behavior <|.. Path
  Behavior <|.. Step
  class Constraint
  <<interface>> Constraint
  Constraint <|.. ArchitectureConstraint
  Constraint <|.. UIUXConstraint
  class Normative
  <<interface>> Normative
  Normative <|.. BusinessRule
  Normative <|.. Requirement
  Normative <|.. AccessRule
  Normative <|.. Grant
  Normative <|.. Knowledge
  AccessRule *-- "1..*" Grant : grants
  ActionStep *-- "*" Outcome : outcomes
  Attribute *-- "*" Attribute : fields
  Constraint *-- "*" ArchitectureConstraint : architecture
  Constraint *-- "*" UIUXConstraint : ui_ux
  Constraint *-- "*" Constraint : constraints
  Design *-- "*" ChannelDesign : channels
  DesignSystem *-- "*" Component : components
  Glossary *-- "1..*" Term : terms
  InteractionContext *-- "1..*" Part : parts
  Model *-- "*" Model : model
  Normative *-- "*" BusinessRule : rules
  Normative *-- "*" ProductRequirement : requirements
  Normative *-- "*" AccessRule : access_rules
  Normative *-- "*" Knowledge : knowledge
  Normative *-- "*" Normative : normative
  Outcome *-- "*" Attribute : fields
  Path *-- "1..*" Step : steps
  TraceableItem *-- "*" Upstream : upstreams
  UIDesign *-- "*" InteractionContext : interaction_contexts
  UseCase *-- "1..*" Path : paths
  UseCase *-- "*" UCRequirement : requirements
  Verification *-- "*" Scenario : scenarios
  Verification *-- "*" Review : reviews
  Verification *-- "*" Verification : verification
```

Grouped:

- [Origin](../model/Origin.md): Who or what a TraceableItem comes from: a Stakeholder or an ExternalSpec.
  - [ExternalSpec](../model/ExternalSpec.md): A source that items rest on, outside the specification, see Sources: a regulation, a standard, the documentation of a vendor, an earlier specification such as PRD 1.0, the help or the design documentation of the product, or a repository of its codebase.
  - [Stakeholder](../model/Stakeholder.md): A person, by their name, or a group, by what it decides, with a say in the product, e.g. `JaneDoe` or `ProductManagement`.
- [Goal](../model/Goal.md): What the product is for, or is not for: a ProductGoal or a ProductNonGoal.
  - [ProductGoal](../model/ProductGoal.md): An outcome that the product commits to, e.g. "Guests order and pay without waiting for staff".
  - [ProductNonGoal](../model/ProductNonGoal.md): What the product does not do, e.g. "No delivery to the guest's home".
- [Normative](../model/Normative.md): A grouping of the Normative items at product level by topic: the BusinessRules, the ProductRequirements, the AccessRules, and the Knowledge, e.g. the facts about the payment provider, or the requirements of the payment.
  - [BusinessRule](../model/BusinessRule.md): A rule of the business that the product enforces, e.g. "A bill is paid only once".
  - [Requirement](../model/Requirement.md): A "shall" statement, narrower than Wiegers' usage, functional or non-functional.
    - [ProductRequirement](../model/ProductRequirement.md): A requirement at product level: shared by two or more use cases, applying at none, such as an NFR, or a need from an ExternalSystem, see Requirement-BR-1.
    - [UCRequirement](../model/UCRequirement.md): A requirement of one use case, written under `## Requirements` of its file, e.g. `UC-12-R1`.
  - [AccessRule](../model/AccessRule.md): A rule of access, at product level: what actors may do with the data of the product, written as grants, each a mask over who, what, and how, see Grant, e.g. `AR-1` "Kiosk guests", with a grant `AR-1-1` over the context `ordering`.
  - [Grant](../model/Grant.md): A grant of an AccessRule, a `###` item under `## Grants` of its file, e.g. `AR-1-1`: a mask over who, what, and how, which enables what it covers.
  - [Knowledge](../model/Knowledge.md): A fact that the product relies on but does not enforce, confirmed or only assumed, e.g. "The payment provider allows Tap to Pay on an unattended kiosk", or "The kitchen screens of both POS systems report Ready through the API".
- [Constraint](../model/Constraint.md): A grouping of the constraints of the product by topic, e.g. those of the payment.
  - [ArchitectureConstraint](../model/ArchitectureConstraint.md): A constraint on the architecture of the product, imposed by an Origin, e.g. "Payments go through one payment provider only".
  - [UIUXConstraint](../model/UIUXConstraint.md): A constraint on how the user interface looks or behaves that no step of a use case states, e.g. "The QR app does not reuse the full-screen linear flow of the kiosk", or "One fixed design that each venue brands".
- Behavior
  - [UseCase](../model/UseCase.md): An actor's goal against the system, described as a set of paths.
  - [Path](../model/Path.md): A sequence of steps that ends in one outcome: the main success scenario, or an extension of it.
  - [Step](../model/Step.md): One line of a path.
    - [ActionStep](../model/ActionStep.md): One actor doing one thing, written as one sentence.
      - [Outcome](../model/Outcome.md): An Entity that an ActionStep writes, whether it creates it, changes it, or deletes it, the fields it writes, and the state it moves into, written in the `outcomes` of the step, see format.md.
        - [Attribute](../model/Attribute.md): A field of an entity or a value object, written as a sub-bullet of its `fields`; a field whose type is an inline ValueObject has its inner fields as sub-bullets under it, see ValueObject.
    - [ReferenceStep](../model/ReferenceStep.md): A step that names another use case, which runs there as written.
- [VerificationCase](../model/VerificationCase.md): The means of verification; its result is a `Verdict`, `pass` or `fail`.
  - [Review](../model/Review.md): The review of items that no Scenario can test, such as an ArchitectureConstraint, a UIUXConstraint, the wording of a screen, or a compliance text. // TODO: its fields are a draft; it records the reviewer, the verdict, the date, and the version reviewed.
  - [Scenario](../model/Scenario.md): A Gherkin scenario in a Feature, a `.feature` file, that tests behavior or a quantified NFR.
- [DesignItem](../model/DesignItem.md): An item of the design of the product, which says how one of its channels works, apart from what the product does: a Shell, an InteractionContext, or a Component.
  - [Component](../model/Component.md): A reusable part of the screens of the channels of kind `ui`, e.g. the lines of a bill, a button, or the frame of an app.
  - [InteractionContext](../model/InteractionContext.md): A place in a channel of kind `ui` where a person does a set of related tasks, e.g. the bill of a table, which the guest reads and pays from; the term comes from usage-centered design.
    - [Part](../model/Part.md): A Component placed in an interaction context: a bullet of its `## Parts`, the link to the component, then `: ` and what it does there, the steps of use cases it does, and the fields of the model it shows, e.g. ``- [`TableQR/BillLines`]: the lines of the bill, [UC-TAB-2-2]; shows [`BillLine`].(article, quantity, price)``.
  - [Shell](../model/Shell.md): The frame of a channel of kind `ui`: what stays around its interaction contexts, its layout and its navigation, and where the channel starts.
- Other
  - [ChannelDesign](../model/ChannelDesign.md): The design of one channel of the product: how a person or another system reaches the product through it.
  - [Design](../model/Design.md): How the product works, apart from what it does: the design system of its channels, the design of each, and later its technical design.
  - [DesignSystem](../model/DesignSystem.md): The Components that the channels of kind `ui` draw, with their styles and their scripts.
  - [Glossary](../model/Glossary.md): The glossary of a specification, `glossary.md` beside its root `README.md`, optional: the important terms that its model does not define, such as a brand, a mode, a document, or an action, for a reader who meets them in its prose or its sources.
  - [Model](../model/Model.md): A grouping of the ModelElements that two or more contexts use alike, by topic, e.g. `Money`.
  - [Term](../model/Term.md): An important term of a specification that its model does not define, in its Glossary: a `###` with the term, under the `##` of its section, and its entry, e.g. `### Online payment` with "Paying from the phone of the guest through the payment provider, not at the POS (PRD 1.0)." It is no item.
  - [UIDesign](../model/UIDesign.md): The design of a channel of kind `ui`: its Shell, `Shell.md`, its design system, `ds/`, with the Components of the channel, and its InteractionContexts, a file each in `ic/`; its `README.md` indexes its Shell, and `ic/README.md` its interaction contexts with their anatomy. `check.py --fix` writes next to each interaction context its anatomy, `ic/<ID>.html`: its drawing, in the shell of the channel and with the values of its profile, each part named under the mouse, with what its component is and what it does there; and next to the `README.md`, `index.html`, the navigation map of the channel, from where it starts.
  - [Upstream](../model/Upstream.md): A link from an item to a TraceableItem upstream of it, written in the `upstreams` field of the item, see format.md.
  - [Verification](../model/Verification.md): A grouping of the VerificationCases at product level by topic: the Scenarios of ProductRequirements, in `.feature` files, and the Reviews.

## Language

```mermaid
classDiagram
  SpecificationItem <|-- LanguageItem
  LanguageItem <|-- Actor
  LanguageItem <|-- Channel
  LanguageItem <|-- Context
  LanguageItem <|-- ModelElement
  LanguageItem <|-- Variation
  Actor <|-- ExternalSystem
  Actor <|-- Role
  Actor <|-- RoleGroup
  Actor <|-- System
  ModelElement <|-- Entity
  ModelElement <|-- EntityGroup
  ModelElement <|-- Enum
  ModelElement <|-- Lookup
  ModelElement <|-- SimpleType
  ModelElement <|-- ValueObject
  Context *-- "*" ModelElement : model
  Context *-- "*" UseCase : uc
  Context *-- "*" Scenario : verification
  Entity *-- "*" Attribute : fields
  Entity *-- "*" Transition : states
  Lookup *-- "1..*" Attribute : fields
  Model *-- "*" ModelElement : elements
  ModelElement *-- "*" BusinessRule : rules
  ValueObject *-- "1..*" Attribute : fields
```

Grouped:

- [Actor](../model/Actor.md): Someone or something that acts in a step of a use case.
  - [ExternalSystem](../model/ExternalSystem.md): A system outside the product that acts in steps, or that the actors of a step act on, e.g. the `POS`, `PaymentProvider`, or a mailer.
  - [Role](../model/Role.md): A user class: people who use the product in one way, e.g. `KioskGuest`; a persona, an invented representative of one, has no element.
  - [RoleGroup](../model/RoleGroup.md): A named set of Roles that perform the same use cases, e.g. `FrontOfHouse`, with `Waiter` and `Host`: the one primary actor of a use case that several Roles perform, and the actor of its steps.
  - [System](../model/System.md): The product, as the actor of a step, e.g. "System closes the [`Bill`]".
- [Channel](../model/Channel.md): A medium that the product provides, through which an Actor, a Role or an ExternalSystem, reaches it, or sees what it does, such as an app, a web page, or an API.
- [Context](../model/Context.md): A boundary within which one model and its language are consistent: every term inside it has exactly one meaning.
- [ModelElement](../model/ModelElement.md): A term of the language of a context, or of the Model of the product: what use cases act on.
  - [Entity](../model/Entity.md): A ModelElement with identity: people tell one from another, whether or not it changes, e.g. a feedback that is never edited, a receipt, or a log entry.
    - [Attribute](../model/Attribute.md): A field of an entity or a value object, written as a sub-bullet of its `fields`; a field whose type is an inline ValueObject has its inner fields as sub-bullets under it, see ValueObject.
    - [Transition](../model/Transition.md): A move of an entity from one state to another, written as a sub-bullet of its `states`.
  - [EntityGroup](../model/EntityGroup.md): A named set of Entities of one context that use cases manage together, or that grants cover together, e.g. `MenuItems`, with `Article` and `Course`.
  - [Enum](../model/Enum.md): A ModelElement that is exactly one of a fixed list of named values, e.g. `OrderType`, `EatIn` or `TakeAway`.
  - [Lookup](../model/Lookup.md): A ModelElement that is a table of values that the product fixes, and changes only with a new version of it, such as a price list: its rows, each selected by the values of its key fields.
  - [SimpleType](../model/SimpleType.md): A ModelElement that is a single value with a format or a range, and has no parts, e.g. `PickupNumber`.
  - [ValueObject](../model/ValueObject.md): A ModelElement of two or more fields that together are one value; two are equal when all their fields are equal.
- [Variation](../model/Variation.md): A dimension along which the product behaves differently, e.g. `Market`, whose variants are its values, e.g. `Germany`, `Austria`.
- Other
  - [Model](../model/Model.md): A grouping of the ModelElements that two or more contexts use alike, by topic, e.g. `Money`.

## Other

- [BuiltInTypes](../model/BuiltInTypes.md): The types that the type of an Attribute, or the `format` of a simple type, starts with (Attribute-BR-2, SimpleType-BR-1).
- [Product](../model/Product.md): The root of the product specification, held by its root `README.md`.
- [Token](../model/Token.md): A named value of the design, such as a colour, a size, or a font, which the styles of the components take in place of a value of their own: a design token, "the single source of truth to name and store a design decision", as the Design Tokens Community Group of the W3C defines it.
