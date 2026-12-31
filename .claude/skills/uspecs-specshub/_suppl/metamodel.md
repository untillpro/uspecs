# The MetaModel, for people

Written by `uspecs.py skill --fix` from the files of [the MetaModel](../metamodel/README.md): the structure of a specification, what each element extends, the links of Tracing, and the fields that hold other elements. The agent reads the files of the MetaModel, not this page.

## Structure

The ProductSpecification and what it holds, from the fields of the MetaModel written `folder`, `section` or `list`; an abstract element has its types in parentheses.

- [ProductSpecification](../metamodel/ProductSpecification.md)
  - model: [Model](../metamodel/Model.md) (optional)
  - contexts: [Context](../metamodel/Context.md)*
  - design: [ProductDesign](../metamodel/ProductDesign.md) (optional)
    - ds: [InteractionDesignSystem](../metamodel/InteractionDesignSystem.md)* (UIDesignSystem)
    - channels: [ChannelDesign](../metamodel/ChannelDesign.md)* (UIChannelDesign)
      - extension: [InteractionDesignSystem](../metamodel/InteractionDesignSystem.md) (optional) (UIDesignSystem)
  - spec_rules: [RuleSet](../metamodel/RuleSet.md) (optional)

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
  class AgentRule {
    id
    statement
    explanation?
    when
    violation
    fix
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
  class DesignItem {
    progress?
  }
  class Origin {
    type
  }
  class Requirement {
    applies_in?
    applies_when?
    progress?
  }
  class InteractionContext {
    supports: ActionStep[]
    leads_to: InteractionContext[]
  }
  class InteractionDesignComponent {
    when
  }
  SpecificationItem <|-- AgentRule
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
  DesignItem <|-- InteractionContext
  DesignItem <|-- InteractionDesignComponent
  InteractionContext <|-- UIInteractionContext
  InteractionDesignComponent <|-- UIComponent
  TraceableItem *-- "*" Upstream : upstreams
  ModelElement *-- "*" BusinessRule : rules
  note for SpecificationItem "qualified_id derived, spec_path derived"
  note for Origin "no upstreams"
  note for Step "status from its use case"
```

- [SpecificationItem](../metamodel/SpecificationItem.md): An item of the product specification.
- [AgentRule](../metamodel/AgentRule.md): A rule for agents, which a specifications hub adds to the format of SpecsHub and to the code, and which an agent applies when it writes and checks when it reads, as no tool does: a ProductSpecRule, a ProjectSpecRule, or a CodeRule.
- [LanguageItem](../metamodel/LanguageItem.md): A SpecificationItem of the ubiquitous language, which TraceableItems name, but which has no links of its own: an Actor, a ModelElement, a Context, a Channel, or a Variation.
- [TraceableItem](../metamodel/TraceableItem.md): A SpecificationItem that takes part in links, e.g. a ProductRequirement or a Path.
- [Actor](../metamodel/Actor.md): Someone or something that acts in a step of a use case.
- [ModelElement](../metamodel/ModelElement.md): A term of the language of a context, or of the Model of the product: what use cases act on.
- [DesignItem](../metamodel/DesignItem.md): An item of the design of the product, which says how one of its channels works, apart from what the product does: an InteractionContext, or an InteractionDesignComponent, each of the concrete class that the design system of its channel tells, e.g. an HTMLInteractionContext and an HTMLComponent.
- [Goal](../metamodel/Goal.md): What the product is for, or is not for: a ProductGoal or a ProductNonGoal.
- [Origin](../metamodel/Origin.md): Who or what a TraceableItem comes from: a Stakeholder, a TargetGroup, or an ExternalSpec.
- [Requirement](../metamodel/Requirement.md): A "shall" statement, narrower than Wiegers' usage, functional or non-functional: what the product does or is, its architecture and its UI and UX included, as Wiegers, the RUP, Larman, and arc42 count a constraint among the requirements.
- [Step](../metamodel/Step.md): One line of a path.
- [VerificationCase](../metamodel/VerificationCase.md): The means of verification that is an item of its own: a Scenario, the method test of ISO 29148 and Wiegers, in Gherkin, which tests behavior and quantified NFRs; its subject is a Context or the ProductSpecification.
- [InteractionContext](../metamodel/InteractionContext.md): A place in a channel where a person or another system does a set of related tasks, e.g. the bill of a table, which the guest reads and pays from; the term comes from usage-centered design.
- [InteractionDesignComponent](../metamodel/InteractionDesignComponent.md): A reusable part of what the channels of a design system show or offer, e.g. the lines of a bill, a button, or the frame of an app.
- [UIInteractionContext](../metamodel/UIInteractionContext.md): An interaction context of a channel with a user interface, a UIChannelDesign: a screen, or a part of one, where a person does a set of related tasks, drawn in the frame of its channel.
- [UIComponent](../metamodel/UIComponent.md): A component of a user interface, e.g. a button, the lines of a bill, or the frame of an app: what it shows, its anatomy, and how it changes as a person uses it, its states, which its description says, styled from the tokens of its design system, a UIDesignSystem.

## Tracing

A copy of the graph of [Tracing](../metamodel/TraceableItem.md#tracing), the links allowed: an arrow joins the type of an upstream to the type of its item, and its label is the type of the link.

```mermaid
graph TD
  subgraph Origin
    Stakeholder
    TargetGroup
    ExternalSpec
  end

  subgraph Goal
    ProductGoal
    ProductNonGoal
  end

  Knowledge

  subgraph Normative
    BusinessRule
    subgraph ProductNormative
      subgraph Requirement
        ProductRequirement
        UCRequirement
      end
      AccessRule
      EntityGrant
      ChannelGrant
    end
  end

  subgraph Behavior
    UseCase
    subgraph VerifiableBehavior
      Path
      subgraph Step
        ActionStep
        ReferenceStep
      end
    end
  end

  subgraph VerificationCase
    Scenario
  end

  subgraph DesignItem
    subgraph InteractionContext
      subgraph UIInteractionContext
        HTMLInteractionContext
      end
    end
    subgraph InteractionDesignComponent
      subgraph UIComponent
        HTMLComponent
      end
    end
  end

  Origin -->|sources| Goal
  Origin -->|sources| Knowledge
  Origin -->|sources| Normative
  Origin -->|sources| UseCase
  Origin -->|sources| DesignItem

  ProductGoal -->|refined by| ProductGoal
  ProductGoal -->|derives| Normative
  ProductGoal -->|derives| UseCase
  BusinessRule -->|derives| ProductNormative

  ProductRequirement -->|refined by| ProductRequirement
  ProductRequirement -->|refined by| UCRequirement

  ReferenceStep -->|references| UseCase
  ActionStep -->|supported by| InteractionContext

  Normative -->|applies at| Behavior
  Knowledge -->|applies at| Behavior
  Knowledge -->|applies at| Normative

  Normative -->|verified by| VerificationCase
  VerifiableBehavior -->|verified by| VerificationCase
```

## Traceable

```mermaid
classDiagram
  SpecificationItem <|-- TraceableItem
  TraceableItem <|-- AccessRule
  TraceableItem <|-- BusinessRule
  TraceableItem <|-- ChannelGrant
  TraceableItem <|-- DesignItem
  TraceableItem <|-- EntityGrant
  TraceableItem <|-- Goal
  TraceableItem <|-- Knowledge
  TraceableItem <|-- Origin
  TraceableItem <|-- Path
  TraceableItem <|-- Requirement
  TraceableItem <|-- Step
  TraceableItem <|-- UseCase
  TraceableItem <|-- VerificationCase
  DesignItem <|-- InteractionContext
  DesignItem <|-- InteractionDesignComponent
  Goal <|-- ProductGoal
  Goal <|-- ProductNonGoal
  Origin <|-- ExternalSpec
  Origin <|-- Stakeholder
  Origin <|-- TargetGroup
  Requirement <|-- ProductRequirement
  Requirement <|-- UCRequirement
  Step <|-- ActionStep
  Step <|-- ReferenceStep
  VerificationCase <|-- Scenario
  InteractionContext <|-- UIInteractionContext
  InteractionDesignComponent <|-- UIComponent
  UIInteractionContext <|-- HTMLInteractionContext
  UIComponent <|-- HTMLComponent
  class Behavior
  <<interface>> Behavior
  Behavior <|.. UseCase
  Behavior <|.. VerifiableBehavior
  class Normative
  <<interface>> Normative
  Normative <|.. BusinessRule
  Normative <|.. ProductNormative
  class ProductNormative
  <<interface>> ProductNormative
  ProductNormative <|.. Requirement
  ProductNormative <|.. AccessRule
  ProductNormative <|.. EntityGrant
  ProductNormative <|.. ChannelGrant
  class VerifiableBehavior
  <<interface>> VerifiableBehavior
  VerifiableBehavior <|.. Path
  VerifiableBehavior <|.. Step
  AccessRule *-- "1..*" EntityGrant : entity_grants
  ActionStep *-- "*" Outcome : outcomes
  ActionStep *-- "*" Channel : channels
  Attribute *-- "*" Attribute : fields
  ChannelDesign *-- "0..1" InteractionDesignSystem : extension
  Glossary *-- "*" Term : terms
  HTMLInteractionContext *-- "1..*" Part : parts
  LibrarySpecification *-- "*" RuleSet : product_spec_rules
  LibrarySpecification *-- "*" RuleSet : project_spec_rules
  LibrarySpecification *-- "*" RuleSet : code_rules
  LibrarySpecification *-- "*" Origin : origins
  Outcome *-- "*" Attribute : fields
  Path *-- "1..*" Step : steps
  ProductDeliverables *-- "1..*" Deliverable : deliverables
  ProductDesign *-- "*" InteractionDesignSystem : ds
  ProductDesign *-- "*" ChannelDesign : channels
  ProjectSpecification *-- "0..1" RuleSet : spec_rules
  ProjectSpecification *-- "0..1" RuleSet : own_code_rules
  ProjectSpecification *-- "1" Architecture : architecture
  ProjectSpecification *-- "*" Issue : issues
  Subsystem *-- "*" SubsystemComponent : components
  Subsystem *-- "*" Subsystem : subsystems
  TraceableItem *-- "*" Upstream : upstreams
  UseCase *-- "1..*" Path : paths
  UseCase *-- "*" UCRequirement : requirements
```

Grouped:

- [Origin](../metamodel/Origin.md): Who or what a TraceableItem comes from: a Stakeholder, a TargetGroup, or an ExternalSpec.
  - [ExternalSpec](../metamodel/ExternalSpec.md): A source that items rest on, outside the specification, see Sources: a regulation, a standard, the documentation of a vendor, an earlier specification such as PRD 1.0, the help or the design documentation of the product, or a repository of its codebase.
  - [Stakeholder](../metamodel/Stakeholder.md): A person, by their name, or a group, by what it decides, with a say in the product, e.g. `JaneDoe` or `ProductManagement`.
  - [TargetGroup](../metamodel/TargetGroup.md): A group of people that the product is for, described without the product, e.g. `OnlineShoppers`, "People who buy online", see Target group.
- [Goal](../metamodel/Goal.md): What the product is for, or is not for: a ProductGoal or a ProductNonGoal.
  - [ProductGoal](../metamodel/ProductGoal.md): An outcome or an impact that the product commits to, e.g. "Guests order and pay without waiting for staff", see Goal.
  - [ProductNonGoal](../metamodel/ProductNonGoal.md): What the product does not do, e.g. "No delivery to the guest's home".
- [Knowledge](../metamodel/Knowledge.md): A fact that the product relies on but does not enforce, confirmed or only assumed, e.g. "The payment provider allows Tap to Pay on an unattended kiosk", or "The kitchen screens of both POS systems report Ready through the API".
- [Normative](../metamodel/Normative.md): The items that state what the product must do: the BusinessRules, the ProductRequirements and the UCRequirements, the AccessRules with their entity grants, and the channel grants of the channels.
  - [BusinessRule](../metamodel/BusinessRule.md): A rule of the business that the product enforces, e.g. "A bill is paid only once".
  - [ProductNormative](../metamodel/ProductNormative.md): The Normative items that the product decides: the ProductRequirements and the UCRequirements, the AccessRules with their entity grants, and the channel grants, every Normative item but a BusinessRule, which the product enforces and does not decide.
    - [Requirement](../metamodel/Requirement.md): A "shall" statement, narrower than Wiegers' usage, functional or non-functional: what the product does or is, its architecture and its UI and UX included, as Wiegers, the RUP, Larman, and arc42 count a constraint among the requirements.
      - [ProductRequirement](../metamodel/ProductRequirement.md): A requirement at product level: shared by two or more use cases, applying at none, such as an NFR, a need from an ExternalSystem, or on the architecture or the UI and UX of the product as a whole, see Requirement-BR-1.
      - [UCRequirement](../metamodel/UCRequirement.md): A requirement of one use case, written under `## Requirements` of its file, e.g. `UC-12-R1`.
    - [AccessRule](../metamodel/AccessRule.md): A rule of access, at product level: what actors may do with the data of the product, written as entity grants, each a mask over who, what, and how, see EntityGrant, e.g. `AR-1` "Kiosk guests", with a grant `AR-1-1` over the context `ordering`.
    - [EntityGrant](../metamodel/EntityGrant.md): A grant of data of an AccessRule, a `###` item under `## Entity grants` of its file, e.g. `AR-1-1`: a mask over who, what, and how, which enables what it covers.
    - [ChannelGrant](../metamodel/ChannelGrant.md): A grant of a Channel, a `###` item under `## Channel grants` of the file of its channel, e.g. `KitchenScreen-CG-1`: which actors may use the channel at all, and under which condition.
- Behavior
  - [UseCase](../metamodel/UseCase.md): An actor's goal against the system, described as a set of paths.
  - [VerifiableBehavior](../metamodel/VerifiableBehavior.md): The parts of a use case that a VerificationCase verifies: its Paths and their Steps, every Behavior but a UseCase.
    - [Path](../metamodel/Path.md): A sequence of steps that ends in one outcome: the main success scenario, or an extension of it.
    - [Step](../metamodel/Step.md): One line of a path.
      - [ActionStep](../metamodel/ActionStep.md): One actor doing one thing, written as one sentence.
        - [Outcome](../metamodel/Outcome.md): An Entity that an ActionStep writes, whether it creates it, changes it, or deletes it, the fields it writes, and the state it moves into, written in the `outcomes` of the step, see format.md.
          - [Attribute](../metamodel/Attribute.md): A field of an entity or a value object, written as a sub-bullet of its `fields`; a field whose type is an inline ValueObject has its inner fields as sub-bullets under it, see ValueObject.
      - [ReferenceStep](../metamodel/ReferenceStep.md): A step that names another use case, which runs there as written.
- [VerificationCase](../metamodel/VerificationCase.md): The means of verification that is an item of its own: a Scenario, the method test of ISO 29148 and Wiegers, in Gherkin, which tests behavior and quantified NFRs; its subject is a Context or the ProductSpecification.
  - [Scenario](../metamodel/Scenario.md): A Gherkin scenario in a Feature, a `.feature` file, that tests behavior or a quantified NFR.
- [DesignItem](../metamodel/DesignItem.md): An item of the design of the product, which says how one of its channels works, apart from what the product does: an InteractionContext, or an InteractionDesignComponent, each of the concrete class that the design system of its channel tells, e.g. an HTMLInteractionContext and an HTMLComponent.
  - [InteractionContext](../metamodel/InteractionContext.md): A place in a channel where a person or another system does a set of related tasks, e.g. the bill of a table, which the guest reads and pays from; the term comes from usage-centered design.
    - [UIInteractionContext](../metamodel/UIInteractionContext.md): An interaction context of a channel with a user interface, a UIChannelDesign: a screen, or a part of one, where a person does a set of related tasks, drawn in the frame of its channel.
      - [HTMLInteractionContext](../metamodel/HTMLInteractionContext.md): An interaction context of a channel that draws with an HTMLDesignSystem, which supports it: its drawing puts together the components of the design system of its channel and of its extension, custom elements of HTML, with example content, and its parts say what each does there and the fields of the model that it shows.
        - [Part](../metamodel/Part.md): A component placed in an HTMLInteractionContext, an HTMLComponent: a bullet of its `## Parts`, the link to the component, then `: ` and what it does there, the steps of use cases it does, and the fields of the model it shows, e.g. ``- [`TableQR/BillLines`]: the lines of the bill, [UC-TAB-2-2]; shows [`BillLine`].(article, quantity, price)``.
  - [InteractionDesignComponent](../metamodel/InteractionDesignComponent.md): A reusable part of what the channels of a design system show or offer, e.g. the lines of a bill, a button, or the frame of an app.
    - [UIComponent](../metamodel/UIComponent.md): A component of a user interface, e.g. a button, the lines of a bill, or the frame of an app: what it shows, its anatomy, and how it changes as a person uses it, its states, which its description says, styled from the tokens of its design system, a UIDesignSystem.
      - [HTMLComponent](../metamodel/HTMLComponent.md): A component of an HTMLDesignSystem, drawn by a custom element, its `tag`, defined in its script part, `<Name>.js` beside its file, and styled by the rule sets of its style part, `<Name>.css`, selected by that tag, with values from the tokens only, which the checker bundles into `components.js` and `components.css` of its design system; the components it draws itself, such as the icons of a button, are its `uses`, so that a change of one shows which others it reaches.
- Other
  - [Architecture](../metamodel/Architecture.md): The root Subsystem of a ProjectSpecification: its components, its subsystems, and its flows, how they interact with each other and with the projects and the systems it uses, the C3 view of C4 for the whole project.
  - [ChannelDesign](../metamodel/ChannelDesign.md): The design of one channel of the product: how a person or another system reaches the product through it, whatever its medium, a screen, an API, or a command line.
  - [Deliverable](../metamodel/Deliverable.md): What is delivered and runs, or is installed, as the container of C4 is, e.g. the web app of the guests, the server app, the mobile app of the staff, a desktop app, or a library released on its own that others take by its version.
  - [Glossary](../metamodel/Glossary.md): The glossary of a specification, `glossary.md` beside its root `_index.md`, optional: the important terms that its model does not define, such as a brand, a mode, a document, or an action, for a reader who meets them in its prose or its sources.
  - [InteractionDesignSystem](../metamodel/InteractionDesignSystem.md): The components that channels draw with, and what they share, such as the tokens of a UI: of any medium, a screen, an API, or a game.
  - [Issue](../metamodel/Issue.md): A problem found in the code of a ProjectSpecification, until it is fixed: not a rule, which says what must hold, not a task, which a tracker holds, and no open question, as it has nothing to decide.
  - [LibrarySpecification](../metamodel/LibrarySpecification.md): What the products and the projects of a SpecificationsHub share, each taking only what it names: rule sets, several of each kind, the design systems that their channels name, and its origins, what those are read from and who owns the projects.
  - [ProductDeliverables](../metamodel/ProductDeliverables.md): The C2 view of a product, in C4 terms: what the product runs on, and how its parts work together, `deliverables.md` at the root of the product specification, beside `design/`, in the folder of a ProductSpecification of a SpecificationsHub.
  - [ProductDesign](../metamodel/ProductDesign.md): How the product works, apart from what it does: its design systems, the design of each of its channels, and later its technical design.
  - [ProjectSpecification](../metamodel/ProjectSpecification.md): The specification of a software project, as a Go project or a Rust project is, not of a repository, which may hold several: defined by its scope, its root, a folder given by its path from the root of its hub, the folder of its SpecificationsHub with `.specshub/`, and patterns in the syntax of `.gitignore` under that root.
  - [RuleSet](../metamodel/RuleSet.md): A folder of rules of one kind, a ProductSpecRuleSet of ProductSpecRules, a ProjectSpecRuleSet of ProjectSpecRules, or a CodeRuleSet of CodeRules: a rule set of the Library, named by its folder, e.g. `library/code-rules/security/`, which a product or a project takes by naming it, or, named `default`, which every product or project of its kind takes with nothing named; or the own rule set of a product, `spec-rules/` at its root, or of a project, `spec-rules/` and `code-rules/` of its folder, named by the product or the project.
  - [Subsystem](../metamodel/Subsystem.md): A part of a ProjectSpecification, recursive: it lists its components, its subsystems, and how they interact, its flows, the C3 view of C4 for its part; the root subsystem of a project is its Architecture, in the file of the project.
  - [SubsystemComponent](../metamodel/SubsystemComponent.md): A component of the code of a Subsystem, as in C4: one unit of code with one responsibility behind one entry point, such as a module or a class with its helpers; a line of `## Components` of its subsystem, or of the file of its project for the Architecture, never a file of its own, its line in the form that ProjectSpecification-BR-1 checks, e.g. ``- Orders, `orders/`: takes an order and keeps its lines``.
  - [Term](../metamodel/Term.md): An important term of a specification that its model does not define, in its Glossary, unless the glossary takes the glossary of an ExternalSpec whole (Glossary-BR-3): a `###` with the term, under the `##` of its section, and its entry, e.g. `### Online payment` with "Paying from the phone of the guest through the payment provider, not at the POS (PRD 1.0)." It is no item.
  - [Upstream](../metamodel/Upstream.md): A link from an item to a TraceableItem upstream of it, written in the `upstreams` field of the item, see format.md.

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
  Channel *-- "1..*" ChannelGrant : channel_grants
  Entity *-- "*" Attribute : fields
  Lookup *-- "1..*" Attribute : fields
  ModelElement *-- "*" BusinessRule : rules
  ValueObject *-- "1..*" Attribute : fields
  Variation *-- "*" Group : groups
```

Grouped:

- [Actor](../metamodel/Actor.md): Someone or something that acts in a step of a use case.
  - [ExternalSystem](../metamodel/ExternalSystem.md): A system outside the product that acts in steps, or that the actors of a step act on, e.g. the `POS`, `PaymentProvider`, or a mailer.
  - [Role](../metamodel/Role.md): A user class: people who use the product in one way, e.g. `KioskGuest`; a persona, an invented representative of one, has no element.
  - [RoleGroup](../metamodel/RoleGroup.md): A named set of Roles that perform the same use cases, e.g. `FrontOfHouse`, with `Waiter` and `Host`: the one primary actor of a use case that several Roles perform, and the actor of its steps.
  - [System](../metamodel/System.md): The product, as the actor of a step, e.g. "System closes the [`Bill`]".
- [Channel](../metamodel/Channel.md): A medium that the product provides, through which an Actor, a Role or an ExternalSystem, reaches it, or sees what it does, such as a web page, an API, or the use of an app by one kind of user; a channel is a use, not an app, and one app may hold several channels, each with its actors and its design, the app named in their descriptions.
- [Context](../metamodel/Context.md): A boundary within which one model and its language are consistent: every term inside it has exactly one meaning.
- [ModelElement](../metamodel/ModelElement.md): A term of the language of a context, or of the Model of the product: what use cases act on.
  - [Entity](../metamodel/Entity.md): A ModelElement with identity: people tell one from another, whether or not it changes, e.g. a feedback that is never edited, a receipt, or a log entry.
    - [Attribute](../metamodel/Attribute.md): A field of an entity or a value object, written as a sub-bullet of its `fields`; a field whose type is an inline ValueObject has its inner fields as sub-bullets under it, see ValueObject.
  - [EntityGroup](../metamodel/EntityGroup.md): A named set of Entities of one context that use cases manage together, or that entity grants cover together, e.g. `MenuItems`, with `Article` and `Course`.
  - [Enum](../metamodel/Enum.md): A ModelElement that is exactly one of a fixed list of named values, e.g. `OrderType`, `EatIn` or `TakeAway`.
  - [Lookup](../metamodel/Lookup.md): A ModelElement that is a table of values that the product fixes, and changes only with a new version of it, such as a price list: its rows, each selected by the values of its key fields.
  - [SimpleType](../metamodel/SimpleType.md): A ModelElement that is a single value with a format or a range, and has no parts, e.g. `PickupNumber`.
  - [ValueObject](../metamodel/ValueObject.md): A ModelElement of two or more fields that together are one value; two are equal when all their fields are equal.
- [Variation](../metamodel/Variation.md): A dimension along which the product behaves differently, e.g. `Market`, whose variants are its values, e.g. `Germany`, `Austria`.
  - [Group](../metamodel/Group.md): Items of a Grouped under a header of its _index.md: `## Name: description`, a `###` within one, or a `####` within a `###`.

## Other

- [BuiltInTypes](../metamodel/BuiltInTypes.md): The types that the type of an Attribute, or the `format` of a simple type, starts with (Attribute-BR-2, SimpleType-BR-1).
- [CodeRule](../metamodel/CodeRule.md): A AgentRule about the code of a project, `CR-n`, which an agent applies when it writes the code and checks when it reads it: what no check of the project catches.
- [Feature](../metamodel/Feature.md): A Gherkin `.feature` file: its `Feature:` line, and its Scenarios.
- [Grouped](../metamodel/Grouped.md): Items of a type, in a folder: its items are files of the folder, its groups are headers of its _index.md, and its subfolders are Grouped of their own.
- [HTMLDesignSystem](../metamodel/HTMLDesignSystem.md): A UI design system whose components are custom elements of HTML, with their styles and their scripts, which the checker bundles, and whose interaction contexts are drawn in HTML, HTMLInteractionContexts.
- [Model](../metamodel/Model.md): The ModelElements that two or more contexts use alike, e.g. `Money`.
- [Normative](../metamodel/Normative.md): The items that state what the product must do: the BusinessRules, the ProductRequirements and the UCRequirements, the AccessRules with their entity grants, and the channel grants of the channels.
- [ProductNormative](../metamodel/ProductNormative.md): The Normative items that the product decides: the ProductRequirements and the UCRequirements, the AccessRules with their entity grants, and the channel grants, every Normative item but a BusinessRule, which the product enforces and does not decide.
- [ProductSpecRule](../metamodel/ProductSpecRule.md): A AgentRule about the specification of a product, `PSR-n`, which an agent applies when it writes a product specification and checks when it reads one, e.g. who an open question names.
- [ProductSpecification](../metamodel/ProductSpecification.md): The specification of a product, the root of a product specification, held by its root `_index.md`.
- [ProjectSpecRule](../metamodel/ProjectSpecRule.md): A AgentRule about the specification of a project, `PJSR-n`, which an agent applies when it writes a project specification and checks when it reads one, e.g. how a project that builds an app of a platform names what it exposes.
- [Specification](../metamodel/Specification.md): A list of SpecificationItems and of Specifications.
- [SpecificationsHub](../metamodel/SpecificationsHub.md): A collection of specifications: the products, the deliverables they run on, and the projects that build them; a specification of specifications, which links each level to the one under it alone.
- [Token](../metamodel/Token.md): A named value of the design, such as a colour, a size, or a font, which the styles of the components take in place of a value of their own: a design token, "the single source of truth to name and store a design decision", as the Design Tokens Community Group of the W3C defines it.
- [Transition](../metamodel/Transition.md): A move of a lifecycle of an entity from one state to another, written as a sub-bullet of its `transitions of <field>`; its states are values of the Enum of that field, see Entity.
- [UIChannelDesign](../metamodel/UIChannelDesign.md): The design of a channel with a user interface, such as an app or a web page: the UIDesignSystem it draws with, its extension, `ds/`, with the components of the channel and its frame, if any, and its interaction contexts, a file each in `ic/`, with their anatomy.
- [UIDesignSystem](../metamodel/UIDesignSystem.md): A design system of user interfaces: the foundations of the screens of the channels that draw with it, its colour, its type, its space, its shape, and its icons, the Tokens that hold their values, and the components of a UI.
- [VerifiableBehavior](../metamodel/VerifiableBehavior.md): The parts of a use case that a VerificationCase verifies: its Paths and their Steps, every Behavior but a UseCase.
