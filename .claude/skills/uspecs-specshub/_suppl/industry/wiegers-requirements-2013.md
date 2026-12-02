# Wiegers and Beatty, Software Requirements

Software Requirements, 3rd edition (Microsoft Press, 2013) argues that most project failures start with requirements problems, and that a small set of practices fixes most of them. You apply those practices according to risk, not as ritual.

Refs:

- https://claude.ai/chat/8e28ec88-595c-4897-bda3-0e8277c792a1

## Levels and types of requirements

The book's core model sorts requirements by level of abstraction:

| Level                   | Captures                                         | Typical home                                   |
|-------------------------|--------------------------------------------------|------------------------------------------------|
| Business requirements   | Why: business objectives, success metrics, scope | Vision and scope document                      |
| User requirements       | Tasks users must accomplish                      | Use cases, user stories, event-response tables |
| Functional requirements | System behaviors ("the system shall…")           | Software requirements specification (SRS)      |

Other types feed or constrain these levels:

| Type                | Notes                                                                                                               |
|---------------------|---------------------------------------------------------------------------------------------------------------------|
| Business rules      | Policies, regulations, formulas. They aren't software requirements themselves, but many requirements come from them |
| Quality attributes  | Nonfunctional properties                                                                                            |
| External interfaces | Connections to users, hardware and other systems                                                                    |
| Constraints         | Limits on design and implementation choices                                                                         |
| Data requirements   | Data items, how they're composed, how they relate                                                                   |
| System requirements | Top level for products that combine hardware and software                                                           |

A feature is a set of related functional requirements that together deliver value to users.

## Development vs management

| Area                     | Activities                                                                                          |
|--------------------------|-----------------------------------------------------------------------------------------------------|
| Requirements development | Elicitation → analysis → specification → validation. These repeat, with each pass refining the last |
| Requirements management  | Baselining, change control, version control, status tracking, traceability                          |

The baseline separates the two areas. It's the reviewed and agreed set of requirements for a release.

## Practices by activity

| Activity              | Key techniques                                                                                                                              |
|-----------------------|---------------------------------------------------------------------------------------------------------------------------------------------|
| Business requirements | Business objectives, success metrics, vision statement, scope and exclusions, context diagram, ecosystem map, feature tree, event list      |
| Voice of the user     | User classes, personas, product champions (one key representative per user class)                                                           |
| Elicitation           | Interviews, workshops, focus groups, observation, questionnaires, document analysis, analysis of existing interfaces and UI                 |
| Analysis              | Analysis models (DFD, swimlane, state-transition, dialog map, decision tables and trees, ERD), data dictionary, prototyping, prioritization |
| Specification         | SRS template, glossary, writing guidelines, keeping TBDs explicit and tracked                                                               |
| Validation            | Peer reviews and inspections, acceptance criteria, tests derived from requirements, prototype evaluation                                    |

## Characteristics of good requirements

| Scope                | Characteristics                                                              |
|----------------------|------------------------------------------------------------------------------|
| A single requirement | Complete, correct, feasible, necessary, prioritized, unambiguous, verifiable |
| The full set         | Complete, consistent, modifiable, traceable                                  |

Writing guidance:

- Keep one requirement per statement, at the right level of detail
- Avoid vague words like "fast", "user-friendly", "support", "and/or", "etc."
- Spell out exceptions and error handling, not just the happy path
- Keep the point of view consistent (user or system)

## Business rules taxonomy

| Type           | Example                                                 |
|----------------|---------------------------------------------------------|
| Fact           | Every order has a unique ID                             |
| Constraint     | A customer must be 18+ to open an account               |
| Action enabler | If stock drops below N, notify the buyer                |
| Inference      | If a payment is 30 days late, the account is delinquent |
| Computation    | Discount formula                                        |

## Quality attributes

| Group                                          | Attributes                                                                                                                   |
|------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------|
| External (users see them)                      | Availability, installability, integrity, interoperability, performance, reliability, robustness, safety, security, usability |
| Internal (developers and maintainers see them) | Efficiency, modifiability, portability, reusability, scalability, verifiability                                              |

Two points recur. Quality attributes have to be measurable, and the book recommends Gilb's Planguage for that (Scale, Meter, Goal, Stretch, Must). They also trade off against each other, so the conflicts have to be prioritized explicitly.

## Prioritization techniques

| Technique                            | When to use it                                                                     |
|--------------------------------------|------------------------------------------------------------------------------------|
| In or out                            | Simplest; small sets                                                               |
| Pairwise comparison or rank ordering | Small sets that need a strict order                                                |
| Three-level scale (high/medium/low)  | Common, but everything tends to drift to "high"                                    |
| MoSCoW                               | Must/should/could/won't, usually tied to a release                                 |
| $100 allocation                      | Stakeholders spread a fixed budget across items                                    |
| Value/cost/risk model                | Weighted scoring of relative benefit, penalty, cost and risk; Wiegers' spreadsheet |

## Requirements management

| Concept                                             | Purpose                                                                              |
|-----------------------------------------------------|--------------------------------------------------------------------------------------|
| Change control process + change control board (CCB) | Every change is proposed, assessed for impact, then decided by the CCB               |
| Impact analysis                                     | Find the affected artifacts and estimate the effort before accepting a change        |
| Requirement attributes                              | Priority, origin, owner, release, rationale                                          |
| Status tracking                                     | Proposed → approved → implemented → verified (or deleted/rejected)                   |
| Traceability matrix                                 | Links objectives → user requirements → functional requirements → design, code, tests |
| Volatility tracking                                 | Watch the rate of change as a project risk signal                                    |

## Customer partnership

The book pairs a Requirements Bill of Rights for Software Customers with a Bill of Responsibilities. Customers have rights, for example to have business analysts (BAs) learn their business, to change requirements once they understand the impact, and to hear about alternatives. They also have responsibilities, for example to make timely decisions, respect developers' cost and feasibility estimates, set realistic priorities, and review requirements. The business analyst sits at the center of this relationship and closes the "expectation gap" between what customers expect and what gets built.

## Adapting to project types

| Project class               | Key adaptation                                                            |
|-----------------------------|---------------------------------------------------------------------------|
| Agile                       | The same practices, done just in time; backlog, stories, acceptance tests |
| Enhancement or replacement  | Gap analysis; don't re-specify the old system's quirks by accident        |
| Packaged (COTS)             | Requirements drive product selection and configuration                    |
| Outsourced                  | More detail and explicit acceptance criteria                              |
| Business process automation | Model the current and target processes first                              |
| Analytics                   | Start from the decisions the system must support                          |
| Embedded/real-time          | Timing, hardware interfaces, state models, safety                         |

## Recurring principles

- Requirements describe the "what", not the "how", though some design constraints are legitimate
- Separate real needs from proposed solutions by asking "why" until you reach the business objective
- Use the vision and scope document to judge every change request, which is how you control scope creep
- Ambiguous and missing requirements are the most expensive defects, and they cost much more to fix the later they're found
- Watch for gold plating, overlooked user classes, and too little user involvement; these are the common requirements risks covered in the final chapter on risk management
- Reuse requirements across projects where you can
- Document only as much as the risk justifies