# Larman, Applying UML and Patterns

Applying UML and Patterns by Craig Larman is a textbook on object-oriented analysis and design, taught along one case study, a point-of-sale system called NextGen POS. It follows the work in the order of an iterative process, the Unified Process (UP): requirements first, then a model of the domain, then the design of objects. Its chapter on use cases is based on Cockburn's book, so it is a second description of the same format.

The second edition (2001) has the subtitle "An Introduction to Object-Oriented Analysis and Design and the Unified Process". The third edition (2004) is the current one, with "and Iterative Development" in place of "and the Unified Process".

Refs:

- [Chapter 6 of the second edition, a course copy](https://courses.cs.duke.edu/cps108/spring04/readings/usecaseslarman.pdf) -- use cases
- [Chapters 5 to 7 of the second edition, a course copy](https://sites.cs.ucsb.edu/~mikec/cs48/project/RequirementsLarman.pdf) -- kinds of requirements, use cases, and the other requirements
- [The second edition at O'Reilly](https://www.oreilly.com/library/view/applying-uml-and/0130925691/)
- [The third edition at O'Reilly](https://www.oreilly.com/library/view/applying-uml-and/0131489062/)
- [GRASP, Wikipedia](https://en.wikipedia.org/wiki/GRASP_(object-oriented_design))
- [Cockburn, Writing Effective Use Cases](cockburn-use-cases-2000.md) -- the book that the use case chapter follows

## Process

How the work is ordered.

### Iterative development

- The UP has four phases: inception, elaboration, construction, and transition. Elaboration and construction are series of short iterations with a fixed length
- Inception is short: it decides whether the project is worth a serious investigation. A chapter of the third edition is titled "Inception is Not the Requirements Phase"
- Requirements are detailed step by step, not up front. In the book's sample plan, 10% of the use cases are written in detail in inception, then 30%, 50%, 70%, and 80 to 90% over four elaboration iterations
- The team starts building the core of the system when about 10% of the requirements are detailed. Building it brings feedback that changes the requirements
- Each iteration can have a short requirements workshop, where users, analysts, and developers write the use cases together
- Written requirements are never correct or complete. What helps is daily contact between the developers and someone who knows the domain and can decide

### Artifacts

The UP names the documents and models, and says when each starts. All requirements artifacts start in inception and are refined in elaboration.

- **Use-Case Model**: the set of all use cases
- **Vision**: the stakeholders' view of the product, in terms of their key needs and the features
- **Supplementary Specification**: the requirements that the use cases do not hold
- **Glossary**: the terms and their definitions
- **Domain Model**: the concepts of the domain
- **Design Model**: the software objects and how they work together. It starts in elaboration, with the design for a small set of risky requirements

## Requirements

What the system must do, and where each kind of requirement is written.

### Kinds of requirements

Requirements are "capabilities and conditions to which the system, and more broadly the project, must conform". The UP sorts them by the FURPS+ model:

- **Functional**: features, capabilities, security
- **Usability**: human factors, help, documentation
- **Reliability**: frequency of failure, recoverability, predictability
- **Performance**: response times, throughput, accuracy, availability, resource usage
- **Supportability**: adaptability, maintainability, internationalization, configurability
- **The "+"**: implementation (resource limits, languages and tools, hardware), interface (constraints from external systems), operations, packaging, and legal

Where each kind is written:

- Functional requirements: in the Use-Case Model, and as a short list of system features in the Vision
- A requirement that belongs to one use case: with that use case, under "Special Requirements"
- Everything else: in the Supplementary Specification
- The quality requirements have a strong influence on the architecture

### Use cases

- **Actor**: something with behaviour, such as a person in a role, a computer system, or an organization
- **Scenario**: one specific sequence of actions and interactions between actors and the system; one path through a use case
- **Use case**: a collection of related success and failure scenarios that describe actors using a system to support a goal
- The question behind every use case: how can using the system provide observable value to the user, or fulfil their goals?
- Use cases are requirements, but not all the requirements. They are text, not diagrams
- A use case is written black-box: it says what the system is responsible for, not how. "The system records the sale", not "the system writes the sale to a database"
- A use case is written in an essential style: it gives the intent of the actor and the responsibility of the system, and keeps the user interface out. "Administrator identifies self", not "Administrator enters ID and password in a dialog box"
- Three formats, by need
  - **Brief**: one paragraph, usually the main success scenario
  - **Casual**: several informal paragraphs that cover various scenarios
  - **Fully dressed**: all steps and variations in detail, with supporting sections
- No format is the best one. What matters is to write the main success scenario and its extensions in some form

The sections of a fully dressed use case, which the book calls "the usecases.org format":

- **Primary actor**: the actor that calls on the system to fulfil a goal
- **Stakeholders and interests**: the list that "suggests and bounds what the system must do"
- **Preconditions**: what is assumed true before a scenario begins. They are not tested within the use case
- **Success guarantee**, or postconditions: what must be true when the use case completes successfully, by the main path or another one
- **Main success scenario**, or basic flow: the typical path that satisfies the stakeholders. Step one is the trigger. All conditions and branches are deferred to the extensions
- **Extensions**, or alternative flows: all other scenarios, of success and of failure. They are often longer than the main success scenario
- **Special requirements**: a quality or a constraint that relates to this use case
- **Technology and data variations list**: a variation in how something is done, not in what is done
- **Frequency of occurrence** and **open issues**
- There is no Trigger field and no Minimal guarantee, which Cockburn's template has

A step is one of three kinds: an interaction between actors, a validation, or a state change by the system. The notation of the extensions is described in the [note on Cockburn](cockburn-use-cases-2000.md#rules-for-extensions).

### Finding use cases

- The level to write at is the elementary business process (EBP): "a task performed by one person in one place at one time, in response to a business event, which adds measurable business value and leaves the data in a consistent state"
  - Its main success scenario has about five to ten steps, and it takes between a few minutes and an hour
  - A use case at this level is a user-goal use case
  - A common mistake is to define many use cases at too low a level
- A subfunction goal, such as "log in", gets a use case only when several user-goal use cases repeat it or need it as a precondition
- Ask "what are your goals?", not "what do you do?". The second question brings back today's procedures; the first opens the way to better solutions
- The procedure
  1. Choose the boundary of the system
  2. Find the primary actors
  3. Find the user goals of each, and raise them to the highest level that is still an EBP
  4. Define one use case per user goal, named after the goal and starting with a verb
- The exception to one use case per goal is CRUD: the goals to create, retrieve, update, and delete are collapsed into one use case, called "Manage X" by idiom
- The primary actor depends on the boundary. For the POS system alone, the cashier is the primary actor of "Process Sale". For the store as a whole, it is the customer
- The actors and their goals are recorded in an actor-goal list, which is a section of the Vision
- External events are a second way to find use cases: a group of events often belongs to one goal

### Actors

An actor is anything with behaviour, including the system under discussion when it calls on other systems. There are three kinds of external actor:

- **Primary actor**: has user goals that are fulfilled by using the system. It is identified to find the user goals
- **Supporting actor**: provides a service to the system, such as a payment authorization service. It is identified to clarify the external interfaces and protocols
- **Offstage actor**: has an interest in the behaviour of the use case and is neither of the two, such as a tax agency. It is identified so that every interest is satisfied
- A primary actor can be another computer system: "Be suspicious if no primary actors are external computer systems"
- A question to ask when looking for actors: is "time" an actor, because the system does something in response to a time event?

### Diagrams and relationships

- Use case diagrams and the relationships between use cases are secondary. Doing use case work means writing text
- A simple use case diagram is a good context diagram: it shows the boundary of the system, what lies outside, and how the system is used
- The relationships include, extend, and generalize organize the text and reduce duplication. They do not change the behaviour or the requirements of the system

### Features

- Use cases replace the long, detailed lists of low-level features, "the system shall ...", of older methods. Such a list has no context, and kept next to the use cases it duplicates them
- A short list of high-level system features is still useful, as a summary in the Vision. A system feature is "an externally observable service provided by the system which directly fulfills a stakeholder need". Fewer than 50 is desirable
- Some products are better described by features than by use cases, such as application servers, databases, and other middleware

### Other requirements

The Supplementary Specification captures the requirements, information, and constraints that are not easily captured in the use cases or the Glossary. Among its parts:

- Functionality that is common across many use cases, such as logging and error handling
- The system-wide qualities: usability, reliability, performance, supportability
- Constraints on the design and the implementation, such as "must run on Linux". A constraint is not behaviour, but it is a requirement. Early design decisions deserve suspicion
- Interfaces: noteworthy hardware, and the software interfaces to external systems
- Legal issues
- Domain rules
- Information in domains of interest: background on the domain, written or pointed to by an expert

Domain rules, also called business rules:

- They "dictate how a domain or business may operate". Company policies, physical laws, and government laws are common ones
- They are not requirements of any one application: "Do not record system features as rules"
- Each is recorded with an ID, the rule, its changeability, and its source. In the book's example, "Signature required for credit payments" has the policy of the credit authorization companies as its source

The Vision:

- It can serve as a formal or informal contract between development and the business
- It holds a problem statement, the key high-level goals and problems of the stakeholders, the user-level goals, a context diagram, and the summary of system features
- It points to the Supplementary Specification and the use cases for the other requirements, and does not repeat them

The Glossary:

- It lists the noteworthy terms: those that are unclear, ambiguous, or need elaboration. It is started early
- In the UP it also plays the role of a data dictionary. A term can have aliases, a description, a format, relationships to other terms, a range of values, and validation rules
- The ranges of values and the validation rules are requirements, with implications for the behaviour of the system
- It also explains composite terms and the nicknames for groups of data that the use cases name, such as "payment authorization request"

## Analysis

A more exact picture of the problem, made before the design. This part was not read; it comes from search results, as "What was checked" says.

### Domain model

- A visual representation of the conceptual classes, or real-world objects, in a domain
- It is drawn as class diagrams in which no operations are defined
- It is not a data model, and its classes are not software classes: a Sale in the domain model is an abstraction of a real-world concept
- It inspires the design of the software objects

### System sequence diagrams

- A system sequence diagram shows, for one scenario of a use case, the events that the external actors generate, their order, and the events between systems
- Every system is a black box; the diagram shows what crosses the boundary
- The events name the system operations

### Operation contracts

- A contract adds detail on what a system operation does, where a use case is not exact enough
- Its sections are the operation with its parameters, cross references to the use cases where it occurs, preconditions, and postconditions
- A postcondition describes a change in the state of the objects of the domain model, in the passive past tense: "A SalesLineItem was created"
- Contracts are written in elaboration, and only for operations that are complex or subtle

## Design

How objects carry out the use cases. This part was not read either.

### Use-case realizations

- The team designs objects that work together to carry out, or realize, the use cases
- Use cases also drive the planning: the work of an iteration is defined by choosing some scenarios or whole use cases

### GRASP

GRASP stands for General Responsibility Assignment Software Patterns: nine principles for deciding which object gets which responsibility. The book introduced them.

- Information Expert
- Creator
- Controller
- Low Coupling
- High Cohesion
- Polymorphism
- Pure Fabrication
- Indirection
- Protected Variations

A later chapter applies the design patterns of the "Gang of Four".

## What was checked

- Read, in course copies of the second edition: chapter 5 on the kinds of requirements, chapter 6 on use cases, and chapter 7 on the other requirements. The groups "Process" and "Requirements" come from them
- Taken from search results, which showed pages of the second edition and slides that quote the book: the domain model, the system sequence diagrams, the operation contracts, the names of the GRASP patterns, the relationships between use cases, and the chapter titles of the third edition
- Not checked: how the third edition differs from the second in the chapters that were read
