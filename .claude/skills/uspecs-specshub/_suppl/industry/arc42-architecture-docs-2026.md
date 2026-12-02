# arc42, a template for architecture documentation

arc42 is "the template for documentation of software and system architecture". Gernot Starke and Peter Hruschka created it in 2005, and it is free and open source. It does not say how to design a system; it says what to write down about one, in twelve sections with fixed names and a fixed order. This note is read from version 9.1 of the template, of October 2026.

Refs:

- [The template, with its help texts](https://github.com/arc42/arc42-template) -- the source of this note: the files under `EN/adoc`
- [arc42.org](https://arc42.org) -- the home of the template
- [The arc42 documentation](https://docs.arc42.org) -- tips and examples for every section
- [Q42, the arc42 quality model](https://quality.arc42.org) -- qualities with definitions and example requirements

## The template

What it is, and how to read it.

### How a section is described

Every section of the template comes with three notes:

- **Contents**: what belongs in the section
- **Motivation**: why it is worth writing
- **Form**: how to write it, such as a table, a diagram, or a list

### The twelve sections

1. Introduction and Goals
2. Architecture Constraints
3. Context and Scope
4. Solution Strategy
5. Building Block View
6. Runtime View
7. Deployment View
8. Cross-cutting Concepts
9. Architecture Decisions
10. Quality Requirements
11. Risks and Technical Debts
12. Glossary

The groups below are an ordering of this note, not of the template: what the architecture answers to, what was built, and what was decided.

## What the architecture answers to

The requirements, the limits, and the surroundings of the system: sections 1, 2, 3, and 10.

### 1. Introduction and Goals

It describes "the relevant requirements and the driving forces that software architects and development team must consider": the business goals, the essential features and functional requirements, the quality goals, and the stakeholders.

- **Requirements Overview**: a short description of the functional requirements, with a link to the requirements documents
  - The form is short text, "probably in tabular use-case format"
  - The excerpt is kept as short as possible, so that it does not repeat the requirements documents
- **Quality Goals**: "The top three (max five) quality goals for the architecture whose fulfillment is of highest importance to the major stakeholders"
  - They are goals for the architecture, not project goals
  - They are concrete, with no buzzwords, and written as a table of goals with scenarios, in order of priority
  - The topics come from ISO 25010 or from Q42
- **Stakeholders**: every person, role, or organization that should know the architecture, has to be convinced of it, has to work with it or with the code, or has to decide about the system
  - The form is a table of role, contact, and expectations
  - The expectations are about the documentation: the stakeholders' functional and quality requirements are not repeated here

### 2. Architecture Constraints

- A constraint is any requirement "that constraints software architects in their freedom of design and implementation decisions or decision about the development process"
- Some constraints go beyond one system and hold for a whole organization
- Architects have to know where they are free and where they are not. Constraints must always be dealt with, but they may be negotiable
- The form is tables with explanations, divided if needed into technical constraints, organizational and political constraints, and conventions, such as programming or naming guidelines

### 3. Context and Scope

It "delimits your system (i.e. your scope) from all its communication partners (neighboring systems and users, i.e. the context of your system)", and so it specifies the external interfaces.

- **Business Context**: all communication partners, users and IT systems, with the domain inputs and outputs of each
  - The system is shown as a black box
  - The form is a diagram, or a table with three columns: the partner, the inputs, the outputs
- **Technical Context**: the technical interfaces, "channels and transmission media", that link the system to its environment
  - It includes a mapping that says which input or output uses which channel
- The interfaces to the partners "are among your system's most critical aspects"

### 10. Quality Requirements

All relevant quality requirements. The most important ones are the quality goals of section 1 and are only referenced here; this section adds those of lesser importance.

- **Quality Requirements Overview**: a summary by category or topic, as a table or as a tree with "quality" as its root
- **Quality Scenarios**: they "make quality requirements concrete and allow to decide whether they are fulfilled (in the sense of acceptance criteria)". A scenario is specific and measurable
  - A **usage scenario** describes the reaction of the running system to a stimulus, such as "The system reacts to a user's request within one second"
  - A **change scenario** describes the desired effect of a modification of the system or of its environment, measured in effort or duration
- The short form of a scenario, favoured by Q42, has three parts
  - Context or background: what kind of system, in what situation
  - Source or stimulus: who or what triggers the behaviour
  - Metric or acceptance criteria: the response, with a measure
- The long form, of the SEI and of Bass, Clements, and Kazman, has eight: an ID, a name, the source, the stimulus, the environment, the artifact, the response, and the response measure

## What was built

The solution, seen from several sides: sections 4 to 8.

### 4. Solution Strategy

A short summary of the fundamental decisions that shape the architecture:

- Technology decisions
- The top-level decomposition of the system, such as an architectural pattern
- How the key quality goals are reached
- Organizational decisions, such as the development process
- Each is motivated by the problem statement, the quality goals, and the key constraints

### 5. Building Block View

The static decomposition of the system into building blocks, with their dependencies. It "is mandatory for every architecture documentation": in analogy to a house, it is the floor plan.

- It is a hierarchy of white boxes and black boxes
  - Level 1 is the white box of the whole system, with a black box for each building block in it
  - Level 2 opens some of those black boxes, and so on
- A white box has an overview diagram, the motivation for the decomposition, the contained building blocks, and the important interfaces
- A black box has
  - Its purpose or responsibility
  - Its interfaces
  - Optionally its quality and performance characteristics, its location in the files, and its open issues
  - Optionally the "Fulfilled requirements (if you need traceability to requirements)"
- There is no template for an interface, because there are too many ways to specify one. In the worst case it needs syntax, semantics, protocols, error handling, restrictions, and versions; in the best case examples or simple signatures are enough

### 6. Runtime View

The behaviour of the building blocks at run time, as scenarios:

- Important use cases or features: how the building blocks execute them
- Interactions at critical external interfaces
- Operation and administration: launch, start-up, stop
- Error and exception scenarios
- The scenarios are chosen for their architectural relevance. A representative selection is enough
- The form can be a numbered list of steps, an activity diagram, a sequence diagram, or a state machine

### 7. Deployment View

- The technical infrastructure that executes the system: locations, environments, computers, channels, and network topology
- The mapping of the building blocks to that infrastructure
- Every relevant environment is documented, such as development, test, and production

### 8. Cross-cutting Concepts

- Practices, patterns, regulations, or solution ideas that concern several building blocks, such as logging or security
- They are the basis of conceptual integrity: the consistency of the architecture
- They are documented in one place, not repeated in each building block
- Only the most needed topics are written; the template says not to try to cover them all

## What was decided

Decisions, risks, and terms: sections 9, 11, and 12.

### 9. Architecture Decisions

- "Important, expensive, large scale or risky architecture decisions including rationales"
- A decision is the selection of one alternative, based on given criteria
- A decision can also be documented locally, such as in the white box of one building block. The most important ones are already in section 4, and are not repeated
- Stakeholders "should be able to comprehend and retrace your decisions"
- The form is an ADR for every important decision, or a list or table ordered by importance, or a section per decision

### 11. Risks and Technical Debts

- A list of the identified technical risks and technical debts, in order of priority
- Each can come with measures to minimize, mitigate, or avoid the risk, or to reduce the debt

### 12. Glossary

- "The most important domain and technical terms that your stakeholders use when discussing the system"
- The aim is that all stakeholders understand a term in the same way, and use no synonyms and no homonyms
- The form is a table of term and definition, with more columns for translations if needed

## What was checked

- Read in full: the English template with its help texts, version 9.1 of October 2026, in a clone of its repository
- Not read: the arc42 documentation site and the Q42 quality model, which the template points to
- The year of creation, 2005, and the names of the authors are from the README of the repository
