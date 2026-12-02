# Glossary

How the sources in this folder define five terms: use case, requirement, goal, constraint, and business rule. An overview comes first, with the nuances that cut across the terms. Then each term has its section: each entry quotes the source, or says that the source has no definition, and a last list says where the sources agree and where they differ. One more section sets out how the sources relate a use case to a functional requirement, which is where they split into two schools. The last, [Terms of the design](#terms-of-the-design), does the same for the terms of the design of the channels, from the four sources of the design.

The sources:

- **Adzic**: [Specification by Example](adzic-spec-by-example-2011.md), 2011
- **arc42**: [the template for architecture documentation](arc42-architecture-docs-2026.md), version 9.1, 2026
- **Cockburn**: [Writing Effective Use Cases](cockburn-use-cases-2000.md), 2001, read in its pre-publication draft of 2000
- **Larman**: [Applying UML and Patterns](larman-uml-patterns-2004.md), second edition, 2001
- **RUP**: [the Rational Unified Process](rup-process-2006.md), edition of 2001
- **SysML**: [the OMG specification](sysml-concepts-2025.md), versions 1.7 of 2024 and 2.0 of 2025
- **Wiegers**: [Software Requirements](wiegers-requirements-2013.md), third edition, 2013

The sources of the design:

- **Constantine**: [Software for Use](constantine-usage-centered-1999.md), 1999, with Lockwood, read in their papers of 1998 to 2006
- **DTCG**: [the Design Tokens Format](dtcg-design-tokens-2025.md), 2025.10, of the Design Tokens Community Group of the W3C
- **Frost**: [Atomic Design](frost-atomic-design-2016.md), 2016
- **IFML**: [the Interaction Flow Modeling Language](ifml-interaction-flow-2015.md), version 1.0 of the OMG, 2015

## Overview

Use case and business rule mean nearly the same in every source that defines them. The nuances are in requirement, goal, and constraint, and in how the terms relate to each other.

- **One word, several meanings**
  - **Requirement**: a capability or condition that the product must have, for Larman, the RUP, SysML 1.7, and Wiegers. For SysML 2.0 it is a constraint that a stakeholder imposes
  - **Goal**: a goal of the business, a goal of an actor, or a goal for the architecture. The word alone does not say which
  - **Constraint**: a restriction on the choices of design, construction, or project, for arc42, Larman, the RUP, and Wiegers. For SysML it is a condition that is true or false
- **Several words, close in meaning**
  - The goal of the business: "business goal" in Adzic and arc42, "enterprise goal" in Larman, "business objective" in Wiegers
  - The goal of a user: "user goal" in Cockburn and Larman, "need" in the RUP, "user requirement" in Wiegers
  - What a use case is for: a goal in Cockburn, Larman, and SysML 1.7, "an observable result of value" in the RUP and SysML 2.0, "an outcome that provides value" in Wiegers
  - The business rule: "domain rule" in Larman
  - The constraint: "design requirement" or "design constraint" in the RUP
- **What is a kind of what**
  - A constraint is a kind of requirement for arc42, Larman, the RUP, and Wiegers. SysML 2.0 has it the other way round: a requirement is a kind of constraint
  - A goal is a requirement in three sources: the objective in SysML 2.0, the quality goal in arc42, and the user requirement in Wiegers
  - A business rule is not a requirement of the software for Larman, the RUP, and Wiegers. It is a source of requirements
  - A use case is the form of the functional requirements for Cockburn, Larman, and the RUP. For Wiegers it is a user requirement, one level above them
- **What the sources leave open**
  - No source defines all five terms, because none gives a formal definition of "goal" alone: each uses the word, or one close to it, as known
  - Larman, the RUP, and Wiegers define the other four. Adzic defines none of the five, and arc42 only the constraint
  - SysML has no business rule

## Use case

- **Adzic**: no definition. The book works with goals, scope, examples, and specifications. It names "slimmed down use cases" only as something to get sign-off on
- **arc42**: no definition. It names use cases only in passing: the overview of the requirements is "probably in tabular use-case format", and the runtime view shows how the building blocks execute "important use cases or features"
- **Cockburn**: "A use case expresses a contract between the stakeholders of a system about its behavior. It describes the system's behavior and interactions under various conditions as it responds to a request on behalf of the stakeholders, the primary actor, showing how the primary actor's goal gets delivered or fails. The use case collects together the scenarios related to the primary actor's goal."
- **Larman**: "a collection of related success and failure scenarios that describe actors using a system to support a goal"
  - He also gives the definition of the Unified Process: "A set of use-case instances, where each instance is a sequence of actions a system performs that yields an observable result of value to a particular actor"
- **RUP**: "A use case defines a set of use-case instances, where each instance is a sequence of actions a system performs that yields an observable result of value to a particular actor."
- **SysML 1.7**: "The use case diagram describes the usage of a system (subject) by its actors (environment) to achieve a goal, that is realized by the subject providing a set of services to selected actors."
- **SysML 2.0**: "A use case definition is a kind of case definition that specifies the required behavior of its subject relative to one or more external actors. The objective of the use case is to provide an observable result of value to one or more of its actors."
- **Wiegers**: "A description of a set of logically related possible interactions between an actor and a system that results in an outcome that provides value to the actor. Can encompass multiple scenarios."

Across the sources:

- All five that define it name the same parts: an actor, a system, a goal or a result of value, and several scenarios
- The RUP and SysML 2.0 speak of "an observable result of value", where Cockburn and Larman speak of a goal
- Cockburn and Larman say outright that a use case holds the failures too
- Only Cockburn makes it a contract between all stakeholders, not only with the actor
- SysML and the RUP make it a model element. In the RUP its content is still text, the flow of events; Cockburn, Larman, and Wiegers treat it as text only

## Requirement

- **Adzic**: no definition. In place of requirements the book speaks of scope, key examples, and a specification with examples
- **arc42**: no definition. It names three kinds, each with its own place in the template: functional requirements, quality requirements, and constraints
  - The functional requirements are only summarized, with a "Link to (hopefully existing) requirements documents"
  - "Quality scenarios make quality requirements concrete and allow to decide whether they are fulfilled (in the sense of acceptance criteria)."
- **Cockburn**: no definition of the term. Use cases "really are requirements", but only the behavioural ones: "They are not all of the requirements"
- **Larman**: "Requirements are capabilities and conditions to which the system -- and more broadly, the project -- must conform"
- **RUP**: "A requirement describes a condition or capability to which a system must conform; either derived directly from user needs, or stated in a contract, standard, specification, or other formally imposed document."
  - **Functional requirements** "specify actions that a system must be able to perform, without taking physical constraints into consideration"
  - Requirements "that are not functional" are "sometimes called non-functional requirements"
- **SysML 1.7**: "A requirement specifies a capability or condition that must (or should) be satisfied. A requirement may specify a function that a system must perform or a performance condition a system must achieve."
  - "Requirements are used to establish a contract between the customer (or other stakeholder) and those responsible for designing and implementing the system."
- **SysML 2.0**: "A requirement definition is a kind of constraint definition that specifies stakeholder-imposed constraints that a design solution must satisfy to be a valid solution."
- **Wiegers**: "A statement of a customer need or objective, or of a condition or capability that a product must possess to satisfy such a need or objective. A property that a product must have to provide value to a stakeholder."
  - **Business requirement**: "A set of information that describes a business need that leads to one or more projects to deliver a solution and the desired ultimate business outcomes."
  - **User requirement**: "A goal or task that specific classes of users must be able to perform with a system, or a desired product attribute."
  - **Functional requirement**: "A description of a behavior that a software system will exhibit under specific conditions."
  - **Nonfunctional requirement**: "A description of a property or characteristic that a software system must exhibit or a constraint that it must respect, other than an observable system behavior."

Across the sources:

- Larman, the RUP, SysML 1.7, and Wiegers share one core: a capability or a condition that the product must have
- Wiegers has levels: business, user, and functional. The RUP has levels too, which it calls requirements types: stakeholder requests, needs and features, and software requirements
- SysML 2.0 turns it around: a requirement is a kind of constraint, imposed by a stakeholder, that can be evaluated as true or false
- Larman lets a requirement bind the project too, not only the system
- arc42 takes the requirements from elsewhere and keeps what the architecture answers to: a summary of the functional ones, the quality requirements, and the constraints

## Goal

- **Adzic**: no definition. A "business goal" is the first link of the chain: the business states the goal, and the team derives the scope from it
- **arc42**: no definition of the word alone. It names two kinds
  - "underlying business goals", one of the driving forces that the architects must consider
  - Quality goals: "The top three (max five) quality goals for the architecture whose fulfillment is of highest importance to the major stakeholders."
  - "We really mean quality goals for the architecture. Don't confuse them with project goals."
  - The quality goals are the most important of the quality requirements
- **Cockburn**: no formal definition. A goal belongs to an actor: "The primary actor has a goal; the system should help the primary actor reach that goal."
  - He names three levels: summary, user goal, and subfunction. The user goal is "the goal the primary actor has in trying to get work done"
- **Larman**: "Customers and end users have goals (also known as needs in the UP) and want computer systems to help meet them"
  - His levels are the enterprise goal, the user goal, and the subfunction goal. A user goal is at the level of an elementary business process
- **RUP**: no definition was found. It speaks of needs: the Vision is written "in terms of the stakeholders key needs and features", and a use case yields "an observable result of value" to an actor
- **SysML 1.7**: no element for it. The word appears only in the description of a use case, which is "to achieve a goal"
- **SysML 2.0**: no "goal", but an objective: "The objective of a case is modeled as a requirement usage to be satisfied by the performance of the case."
  - A stakeholder's interest has its own element: "A concern definition is a kind of requirement definition that represents a stakeholder concern."
- **Wiegers**: no entry for "goal". The term for the business level is business objective: "A financial or nonfinancial business benefit that an organization expects to receive as a result of a project or some other initiative."
  - A goal of users is a user requirement, as quoted above

Across the sources:

- There are three kinds of goal
  - A goal of the business: the business goal of Adzic and of arc42, Larman's enterprise goal, Wiegers' business objective
  - A goal of an actor: Cockburn's and Larman's user goal, Wiegers' user requirement
  - A goal for the architecture: arc42's quality goal
- Larman puts both on one scale, from the enterprise goal down to the subfunction goal. Wiegers keeps them apart, as two levels of requirement
- Cockburn and Larman give the actor's goal levels; the others do not
- SysML 2.0 makes the goal a requirement in the model. In arc42 a quality goal is a requirement too: one of the most important quality requirements

## Constraint

- **Adzic**: no definition
- **arc42**: "Any requirement that constraints software architects in their freedom of design and implementation decisions or decision about the development process."
  - "These constraints sometimes go beyond individual systems and are valid for whole organizations and companies."
  - They can be divided into "technical constraints, organizational and political constraints and conventions"
- **Cockburn**: no definition. What comes closest is his "technology and data variations", the different ways of doing one step
- **Larman**: "Constraints are not behaviors, but some other kind of restriction on the design or project. They are also requirements, but are commonly called 'constraints' to emphasize their restrictive influence."
- **RUP**: it is one kind of requirement: "A design requirement, often called a design constraint, specifies or constrains the design of a system."
  - Its glossary has only the UML sense: "A semantic condition or restriction."
- **SysML 1.7**: no bare "constraint", but a constraint block: "A constraint block is a block that packages the statement of a constraint so it may be applied in a reusable way to constrain properties of other blocks."
- **SysML 2.0**: "A constraint definition is a kind of occurrence definition that defines a logical predicate." It has a Boolean result
- **Wiegers**: "A restriction that is imposed on the choices available to the developer for the design and construction of a product. Other types of constraints can restrict the options available to project managers. Business rules often impose constraints on business operations and hence on software systems."

Across the sources:

- arc42, Larman, the RUP, and Wiegers mean the same thing: a restriction on the choices of design, construction, or project. All four count it as a requirement, and Larman, the RUP, and Wiegers as one of a non-behavioural kind
- SysML means something else: a condition on properties that is true or false, such as an equation
- Wiegers ties it to the next term: a business rule often imposes a constraint

## Business rule

- **Adzic**: no definition
- **arc42**: the template does not have the term
- **Cockburn**: no definition. Business rules are outside the use cases, as one of the kinds of requirement that the use cases link to: "The business rules get documented because the system must enforce them on behalf of the stakeholders."
- **Larman**: he prefers "domain rule": "Domain rules dictate how a domain or business may operate. They are not requirements of any one application"
  - "Company policies, physical laws, and government laws are common domain rules. They are commonly called business rules"
  - "Rules are not application requirements. Do not record system features as rules."
- **RUP**: "A declaration of policy or condition that must be satisfied within the business."
  - Business rules are an artifact of business modelling, and an input to the requirements: they trace to the user needs and the features
- **SysML**: neither version has the term
- **Wiegers**: "A policy, guideline, standard, regulation, or computational formula that defines or constrains some aspect of the business."

Across the sources:

- Larman, the RUP, and Wiegers agree on what it is, a policy, law, or formula of the business, and on what it is not, a requirement of the software
- All three see it as a source of requirements, and Larman records for each rule its source and how likely it is to change
- Cockburn agrees on the place: outside the use cases, enforced by the system for the stakeholders

## Use case and functional requirement

The sources split into two schools on how a use case relates to a functional requirement.

A use case is the form that functional requirements take. This is the school of Cockburn and of the RUP, and Larman follows it:

- **Cockburn**: "They really are requirements. You shouldn't have to convert them into some other form of behavioral requirements."
- **RUP**: functional requirements "are often best described in a use-case model and in use cases"
  - What does not fit goes elsewhere: "The Supplementary Specifications capture the system requirements that are not readily captured in the use cases of the use-case model."
  - A use case is tracked as a requirement, "as well as perhaps individual statements within the use case properties"
- **Larman**: "Requirements are primarily recorded in use cases (the Use-Case Model); other requirements techniques (such as functions lists) are secondary, if used at all."

A use case is a user requirement, and functional requirements are derived from it. This is the school of Wiegers:

- A user requirement is "A goal or task that specific classes of users must be able to perform with a system", and "Use cases, user stories, and scenarios are common ways to represent user requirements."
- A functional requirement is a separate thing, at a lower level: "A description of a behavior that a software system will exhibit under specific conditions."
- From his article on use cases: "By focusing on essential use cases, stripped of implementation constraints or alternatives, the analyst can derive software requirements"

The other three sources:

- **SysML 1.7** has the two as separate model elements, linked the other way round: "a use case or activity diagram may be used to refine a text-based functional requirement"
- **arc42** takes no side. One remark leans to the first school: its "Short description of the functional requirements" is "probably in tabular use-case format"
- **Adzic** uses neither term

What follows:

- "A functional requirement is not a use case" is true in the school of Wiegers, and not true in the school of Cockburn and the RUP
- What holds in both schools: the use cases are not all of the requirements. Cockburn says so in those words, the RUP has the Supplementary Specifications, and Wiegers has the other requirement types
- A model that keeps the functional behaviour in the use cases, in their steps, and in the requirements inside them, and that keeps everything else as a separate Requirement, follows the school of the RUP. For such a model the safe statement is "a Requirement is not a use case", and not a general claim about functional requirements

## Terms of the design

How the four sources of the design define its terms. The design picks up where the use case stops: Cockburn and Larman keep the user interface out of the use case, whose steps show the intent of the actor and not the movements, in an essential style, Larman's "Administrator identifies self", not "Administrator enters ID and password in a dialog box".

### Interaction context

- **Constantine**: "an interaction context; a portion of a user interface within which a user can interact with a system; for example, a screen, dialog box, window, or the like", the glossary of 2000, under "view"
  - What it becomes: "Each interaction context becomes a page, screen, dialogue, or other part of the actual user interface."
  - Its link to the use cases: a tool "would enable the designer to move between interaction contexts and the task cases they support or between steps in a narrative and the abstract components supporting the steps"
- **IFML**: the ViewContainer, "an element of the interface that aggregates other ViewContainers and/or ViewElements displaying content"
- **Frost**: no definition; his nearest are the template, "page-level objects that place components into a layout and articulate the design's underlying content structure", and the page, "specific instances of templates that show what a UI looks like with real representative content in place"
- **DTCG**: none

Across the sources: Constantine names the place by what the user does in it, and leaves open whether it becomes a screen, a dialog, or a page; IFML names the element of the interface that holds the content; Frost names the layout and its real content. Only Constantine links it to the steps of the use cases, with the word "support".

### Component

- **Constantine**: the abstract component, a tool or a material: "Abstract tools represent commands, operations, operators, or other active components that cause an action of some sort. Abstract materials consist of the data, information, containers or objects that are operated upon or affected by tools."
- **IFML**: the ViewComponent, "an element of the user interface that displays content or accepts input"
- **Frost**: the atom, the molecule, and the organism, in a hierarchy: atoms are "basic HTML elements like form labels, inputs, buttons, and others that can't be broken down any further without ceasing to be functional"
- **DTCG**: none; it names the component tokens, which "provide design decisions at the component level"

Across the sources: all three that define it make it the unit the screens are built from; Frost ranks components by size, Constantine by what they do, IFML by what they show or take.

### Design system

- **Frost**: no definition of his own; "The cornerstones of good design systems are style guides, which document and organize design materials while providing guidelines, usage, and guardrails"; the pattern library "serves as a centralized hub of all the UI components that comprise your user interface"
- **DTCG**: "Design tokens are indivisible pieces of a design system such as colors, spacing, typography scale."
- **Constantine**: the "visual and interaction scheme", "a sort of abstract style guide"
- **IFML**: none; it leaves the layout, the style, and the look out of its scope

### Design token

- **DTCG**: "The single source of truth to name and store a design decision, distributed so teams can use it across design tools and coding languages."; in its format, "A (Design) Token is information associated with a human readable name, at minimum a name/value pair."
- **Frost**, **Constantine**, **IFML**: none

### Navigation map

- **Constantine**: "a navigation map that shows how all the different interaction contexts are interconnected so that the user can navigate among them", the second part of a complete content model
- **IFML**: the NavigationFlow, which "represents navigation or change of ViewElement focus, the triggering of Action processing, or a SystemEvent"; it marks no start of the application
- **Frost**, **DTCG**: none

### Binding to the domain

- **IFML**: "DataBinding represents the binding of the system with an instance of an element of the DomainModel such as a table, an object, an XML file, etc."
- **Constantine**: the materials are named after "the object, class, data element, or the like being represented"
- **Frost**, **DTCG**: none

## What was checked

Every quote was read in a text of the source itself:

- **Adzic**: chapter 1 in the publisher's sample, and the table of contents. The remark on "slimmed down use cases" comes from a reviewer's notes that InfoQ reproduces
- **arc42**: [the English template with its help texts](https://github.com/arc42/arc42-template), version 9.1, read in full in a clone of its repository. A search of it found no "business rule"
- **Cockburn**: [the pre-publication draft](https://kurzy.kpi.fei.tuke.sk/zsi/resources/CockburnBookDraft.pdf), including its glossary
- **Larman**: [chapters 5 to 7 of the second edition](https://sites.cs.ucsb.edu/~mikec/cs48/project/RequirementsLarman.pdf), in a course copy
- **RUP**: [the edition of 2001](https://cin.ufpe.br/~if682/RUP/process/workflow/requirem/co_req.htm), in a university mirror: its concept pages, artifact pages, and glossary. The download of the glossary broke off, so its entries after "scenario" were not read
- **SysML**: the specifications of the OMG, [version 1.7](https://www.omg.org/spec/SysML/1.7/PDF) and [version 2.0](https://www.omg.org/spec/SysML/2.0/Language/PDF). A search of both found no "business rule"
- **Wiegers**: [the glossary of the third edition](https://people.eecs.ku.edu/~saiedian/812/Project/Wiegers-Resources/Glossary/Requirements%20Engineering%20Glossary.html), in a course copy, and his article [Listening to the Customer's Voice](https://www.cs.hmc.edu/~markk/SWE_copies/usecase.html) for the sentence on deriving requirements

The quotes leave out what only points elsewhere: cross-references such as "(see 7.22)" in SysML, and citation marks such as "[Ross97]" in Larman. Some stop before the end of the sentence.

"No definition" means that none was found in the parts that were read. For Adzic and Larman, and for the abridged draft of Cockburn, that is not the whole book. For arc42 it is the whole template, but not the documentation site that the template points to.
