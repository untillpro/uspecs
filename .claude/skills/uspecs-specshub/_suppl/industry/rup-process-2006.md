# RUP, the Rational Unified Process

The Rational Unified Process is a software engineering process that Rational Software, and later IBM, sold as a product: a web site of guidance on who does what, when, and with which document. It "provides a disciplined approach to assigning tasks and responsibilities within a development organization", and its goal is "to ensure the production of high-quality software that meets the needs of its end users within a predictable schedule and budget". It is the commercial form of the Unified Process that [Larman's book](larman-uml-patterns-2004.md) follows, and it is driven by use cases.

This note is read from the edition of 2001. The last release that was checked is 7.0.1, of 2006, in which the definition of a requirement and its tie to use cases are the same.

Refs:

- [RUP 2001, a university mirror](https://cin.ufpe.br/~if682/RUP/process/ovu_proc.htm) -- the overview; the other pages of this edition are under the same address
- [RUP 2001, Concepts: Requirements](https://cin.ufpe.br/~if682/RUP/process/workflow/requirem/co_req.htm)
- [RUP 2001, Concepts: Types of Requirements](https://cin.ufpe.br/~if682/RUP/process/workflow/requirem/co_reqty.htm)
- [RUP 2001, Concepts: Traceability](https://cin.ufpe.br/~if682/RUP/process/workflow/requirem/co_trace.htm)
- [RUP 2001, Guidelines: Use Case](https://cin.ufpe.br/~if682/RUP/process/modguide/md_uc.htm)
- [RUP 7.0.1, Concept: Requirements](https://home.iscte-iul.pt/~hro/RUPSmallProjects/core.base_rup/guidances/concepts/requirements_62E28784.html) -- a mirror of the later release
- [RUP 7.0.1, What's New](https://home.iscte-iul.pt/~hro/RUPSmallProjects/core.base_rup/guidances/supportingmaterials/whats_new_rup_E440353B.html) -- the list of releases

## Process

How the work is organized.

### Two dimensions

- **Time**: the life of a project, in phases, iterations, and milestones
- **Disciplines**: the kinds of work, each with its activities, roles, and artifacts
- The emphasis shifts over time: early iterations spend more on requirements, later ones more on implementation

### Phases and milestones

A project passes through four phases, and each ends with a major milestone, where it is decided whether to go on.

- **Inception**: get all stakeholders to agree on the objectives of the project, its scope, and whether it is worth doing. It ends with the Lifecycle Objectives milestone
- **Elaboration**: baseline the architecture, from the most significant requirements and an assessment of risk. It ends with the Lifecycle Architecture milestone
- **Construction**: clarify the remaining requirements and complete the system on that architecture. It ends with the Initial Operational Capability milestone
- **Transition**: make the software available to its end users. It ends with the Product Release milestone
- A typical first project spends about 5%, 20%, 65%, and 10% of its effort in the four phases
- Each phase is a series of iterations, and each iteration ends with an executable release

### Disciplines

- Business Modeling
- Requirements
- Analysis and Design
- Implementation
- Test
- Deployment
- Configuration and Change Management
- Project Management
- Environment

### Best practices

- Develop iteratively
- Manage requirements
- Use component architectures
- Model visually, with the UML
- Continuously verify quality
- Manage change

## Requirements

What the process says a requirement is, and where each kind is written.

### What a requirement is

- "A condition or capability to which a system must conform"
- Requirements are sorted by the FURPS+ model: functionality, usability, reliability, performance, supportability, and more
- **Functional requirements** "specify actions that a system must be able to perform, without taking physical constraints into consideration. These are often best described in a use-case model and in use cases."
- **Non-functional requirements** describe attributes of the system or of its environment. Some may be captured in use cases; "those that cannot may be specified in Supplementary Specifications"
- The "+" stands for four more kinds
  - **Design requirement**, "often called a design constraint": it "specifies or constrains the design of a system"
  - **Implementation requirement**: it constrains the coding or construction, such as required standards and languages
  - **Interface requirement**: an external item that the system must interact with, and constraints on that interaction
  - **Physical requirement**: a physical characteristic that the system must have

### Types of requirements

The RUP keeps requirements at several levels of abstraction, which it calls requirements types.

- **Stakeholder requests**: wishes and formal requests of customers, users, and others
- **User needs and features**: the key needs, and the features of the system that answer them. A feature is "an externally observable service provided by the system which directly fulfills a stakeholder need"
- **Software requirements**: the detailed requirements, in use cases and in the Supplementary Specifications
- A use case is tracked as a requirement, "as well as perhaps individual statements within the use case properties"
- Business rules and vision statements trace to the user needs and the features

### Requirements artifacts

- **Stakeholder Requests**: any request a stakeholder has on the system, and references to external sources that the system must comply with
- **Vision**: "the stakeholders view of the product to be developed, specified in terms of the stakeholders key needs and features". It is the contractual basis for the more detailed requirements
- **Use-Case Model**: "a model of the system's intended functions and its environment", which "serves as a contract between the customer and the developers"
- **Use Case**: one unit of that model, described below
- **Supplementary Specifications**: "the system requirements that are not readily captured in the use cases of the use-case model"
  - Legal and regulatory requirements, and application standards
  - Quality attributes: usability, reliability, performance, supportability
  - Operating systems and environments, compatibility, and design constraints
- **Software Requirements Specification**: the complete software requirements. With use-case modelling it is a package of the use cases and the Supplementary Specifications that apply
- **Glossary**: the important terms of the project
- **Business Rules**: "declarations of policy or conditions that must be satisfied". They belong to business modelling

### Requirements management

- "A systematic approach to finding, documenting, organizing and tracking the changing requirements of a system"
- It also means keeping agreement between the customer and the project team as the requirements change
- Its keys are a clear statement of each requirement, attributes for each requirement type, and traceability to other requirements and artifacts
- The skills it takes: problem analysis, understanding stakeholder needs, defining the system, managing the scope of the project, refining the system definition, and managing changing requirements

## Use cases

How the process defines and writes a use case.

### What a use case is

"A use case defines a set of use-case instances, where each instance is a sequence of actions a system performs that yields an observable result of value to a particular actor."

- **Use-case instance**: one specific flow of events through the system. A use case groups the related flows
- **System performs**: the system provides the use case
- **An observable result of value**: the actor can do a task that has an identifiable value. This sets the size: a use case must not be too small
- **A particular actor**: the actor keeps a use case from growing too large, since each actor has its own demands
- An action starts when an actor signals the system, or when the system gets a time event
- The use cases together "constitute all the possible ways of using the system"

### Properties of a use case

- **Name** and **brief description**
- **Flow of events**: "what the system does in regard to the use case (not how specific problems are solved by the system)", in words that the customer understands
- **Special requirements**: the requirements on the use case that the flow of events does not cover, such as non-functional ones
- **Preconditions** and **postconditions**
- **Extension points**: the places in the flow of events where another use case can insert behaviour
- **Relationships** to actors and to other use cases, and diagrams

### Flow of events

- It has two main parts: the **basic flow**, which covers what normally happens, and the **alternative flows**, which cover optional, exceptional, and varying behaviour
- The alternative flows are "detours" from the basic flow: some return to it, and some end the use case
- Each alternative flow states where in the basic flow it can start, the condition for it to start, and how the basic flow is resumed or how the use case ends
- Both parts are divided into steps or subflows. A subflow has a clear purpose and is done entirely or not at all
- What to write
  - How the use case starts and ends
  - What data the actor and the use case exchange
  - No details of the user interface, unless they are needed to understand the behaviour
  - The flow of events and not only the functionality: start every action with "When the actor ..."
  - Only the events that belong to this use case
  - No vague words, such as "for example", "etc.", and "information"
  - The same terms as in the other use cases, kept in a glossary
- Test designers use this text to identify test cases

### Preconditions and postconditions

- A precondition is "the state of the system and its surroundings that is required before the use case can be started". It is a constraint on when the use case can start, not the event that starts it
- A postcondition is the states the system can be in after the use case has ended. It must be true whichever alternative flow ran, so it covers failure too
- Both describe states that the user can observe
- They are used only when the readers of the use case find them useful

### How much to write

- Use cases are found and briefly outlined in inception. Those that matter for the architecture are detailed in elaboration, and the rest in construction
- A use case always starts as a step-by-step outline of the basic flow. A simple use case needs no more than that outline
- A project decides how far it goes: only the major flows, only the most important use cases, with or without preconditions and postconditions
- "Some projects apply use cases informally to discover requirements, but document and maintain these requirements in another form"
- Use cases that are often overlooked: the start and stop of the system, the maintenance of the system and of its data, and functions that change the behaviour of the system

## Traceability

How the requirements are tied to each other and to what follows from them.

### What it is

- "Traceability is the ability to trace a project element to other related project elements, especially those related to requirements"
- The elements involved are called traceability items: the types of requirements, elements of the analysis and design models, test artifacts, and the documentation and training material for users
- Each traceability item has its own attributes, for tracking such things as status, benefit, and risk

### Purpose

- Understand the source of requirements
- Manage the scope of the project
- Manage changes to requirements
- Assess the impact of a change in a requirement on the project
- Assess the impact of a failed test on requirements
- Verify that the implementation fulfils all requirements
- Verify that the application does only what it was intended to do

### The typical chain

- Business Rules and Stakeholder Requests are the input
- They are translated into the key needs and the features, in the Vision
- The Use-Case Model outlines how the features become the functionality of the system
- The details are in the Use Cases, and the other requirements in the Supplementary Specifications
- From there the chain goes on to the design, the tests, and the documentation for the user

### Suspect links

When a requirement, or another traceability item, changes at either end of a link, all links of that item are marked as "suspect". The responsible role then reviews whether the items at the other ends must change too.

## What was checked

- Read, in a university mirror of the edition of 2001: the overview, the phases and milestones, the list of disciplines, the titles of the best practices, the concepts "Requirements", "Types of Requirements", "Requirements Management", and "Traceability", the guideline "Use Case", and the artifact pages named above
- Checked in a mirror of release 7.0.1: the definition of a requirement, the sentence on functional requirements and use cases, and the list of releases. The rest of that release was not compared with the edition of 2001
- Not read: the disciplines other than requirements, and the pages of the best practices beyond the one on requirements
- The name of the file carries 2006, the year in the copyright line of release 7.0.1. Later versions of the product may exist; none was found
