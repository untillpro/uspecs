# Rules: supplements

- Terms comparison with what we have in the industry
  - Most valuable detailed definitions
  - Differences with our approach
- Caveats

The terms are in [metamodel/README.md](../metamodel/README.md) and [glossary.md](../glossary.md) of the skill, and the rules across elements in its [rules/](../rules/README.md), and this file follows them. Sources not given a link here are in the notes under [industry/](industry/glossary.md).

## Terms

### Link

#### Definitions in the industry

- **SysML 1.7** has five relationships for requirements, each a dependency with a client and a supplier:
  - **Derive**: "The “derive requirement” relationship relates a derived requirement to its source requirement."
  - **Refine**: "The refine requirement relationship can be used to describe how a model element or set of elements can be used to further refine a requirement."
  - **Satisfy**: "The satisfy relationship describes how a design or implementation model satisfies one or more requirements."
  - **Verify**: "The verify relationship defines how a test case or other model element verifies a requirement."
  - **Trace**: "A generic trace requirement relationship provides a general-purpose relationship between a requirement and any other model element." Its semantics "are quite weak", and it is not to be used together with the other four
- **RUP**: when an item at either end of a link changes, all its links are marked "suspect" until someone reviews them
- **Wiegers**: a requirements traceability matrix is the table of the links

#### Differences with our approach

- **Names of the links**
  - Ours: sources, derives, refined by, applies at, verified by
  - SysML: derive, refine, satisfy, verify, trace. Its property names read from the requirement, like ours: `/refinedBy`, `/verifiedBy`
- **Derives**
  - Ours: a ProductGoal derives use cases and Normative items; a BusinessRule derives the Normative items that the product decides, a requirement, an AccessRule, or a grant
  - SysML: derive links two requirements only. SysML 1.7 has no element for a goal
- **Refined by**
  - Ours: a requirement refined by a narrower requirement, and a goal by a narrower goal
  - KAOS: a goal is refined by goals, by asking how, see [Goals, outcomes, and non-goals](industry/goals-outcomes-2026.md)
  - SysML: a model element, often a use case, refines a requirement; a narrower requirement is a sub-requirement by containment, or a derived one
- **Applies at**
  - Ours: says where a BusinessRule or a Requirement holds in the behaviour: a use case, a path, or an action step
  - No source has it. The closest is the RUP's special requirements of a use case, which are written in the use case itself
- **Verified by**
  - Ours: one link, whatever the type of VerificationCase; the item is verified only when the VerificationCase passes
  - SysML: the same. One relationship, verify, whatever the method, listed on the requirement as `/verifiedBy` before any verdict
- **Suspect links**
  - Ours: none yet
  - The RUP: a change at either end marks a link for review

#### Caveats

1. "Refined by" means something else in SysML, where a use case refines a requirement. Ours links two requirements

### Upstream, downstream

#### Definitions in the industry

- **SysML 1.7**: each relationship is a dependency between a client and a supplier. For derive, "the client of a «deriveReqt» relationship" is the derived requirement and the supplier is its source

#### Differences with our approach

- Ours: links read upstream → downstream, from the source to what follows from it
- SysML: a UML dependency arrow points from the client to the supplier, that is, from downstream to upstream

#### Caveats

1. The arrows run the other way in SysML. A reader who knows SysML diagrams should be warned

### Derived

#### Definitions in the industry

- **SysML 1.7**: a requirement carries the other end of each relationship as a derived property, written with a slash, the UML notation for a derived property: `/derivedFrom`, `/refinedBy`, `/satisfiedBy`, `/verifiedBy`, `/tracedTo`

#### Differences with our approach

- Ours: a derived field is marked "(derived)" in the Field column, not with a slash

#### Caveats

1. "Derived" has two meanings in this model: the "derives" link between items, and a derived field of an element, computed and never written. SysML has both too, and marks the second with a slash

### Verification

#### Definitions in the industry

- **Wiegers**: verification is "The process of evaluating a project deliverable to determine whether it satisfies the specifications on which it was based. Often stated as "Are we building the product right?""
- **Wiegers**: validation is "The process of evaluating a project deliverable to determine whether it satisfies customer needs. Often stated as "Are we building the right product?""
- **SysML 2.0**: "The objective of a verification case is to verify that the verification subject satisfies one or more specific requirements"

#### Differences with our approach

- **What is evaluated**
  - Ours: the product against its specification, as in Wiegers. The result is kept per item, as the status Verified, and never passes to another item; which items must be verified is a rule under Verified
  - Wiegers: a project deliverable against its specifications. SysML 2.0: the subject against requirements

#### Caveats

1. Verification is not validation. A use case can be verified, its Scenarios passing, and still not be what the customer needs. The MetaModel has no validation yet
2. "Satisfies" is Wiegers' plain word here, not SysML's satisfy relationship, in which a design satisfies a requirement

### Verified

#### Definitions in the industry

- **Wiegers**: verification is "The process of evaluating a project deliverable to determine whether it satisfies the specifications on which it was based."
- **SysML 2.0**: the verdict of a verification case is pass, fail, inconclusive, or error
- **SysML 1.7**: the verdict of a test case is "the verification result"
- **RUP**: one purpose of traceability is to verify that the implementation fulfils all requirements

#### Differences with our approach

- **Result**
  - Ours: a Scenario passes or does not, and an item is verified when every Scenario directly downstream of it passes, or, with none, when it writes `progress: verified`
  - SysML 2.0: four verdicts, pass, fail, inconclusive, and error
- **What is verified**
  - Ours: requirements, those on the architecture and the UI and UX included, and the paths of use cases
  - SysML: requirements. In SysML 2.0 a use case is verified through its objective, which is a requirement

#### Caveats

1. "Verified" means passed, as in SysML and Wiegers. An item with a VerificationCase that has not run yet is not verified
2. A Journey is never verified on its own; only the use cases it names are

## Rules

### Open points

#### Definitions in the industry

- **Wiegers**: keep TBDs explicit and tracked
- **Cockburn** and **Larman**: open issues, as related information of a use case
- **arc42**: a building block can list its open issues

#### Differences with our approach

- **Where they are written**
  - Ours: an open question, a GitHub alert in the item the point concerns, numbered, with its owner, kind, severity, quote, and problem
  - Wiegers: TBD marks in the text, the same idea. Cockburn and Larman: a field of the use case

#### Caveats

1. An open question once answered stays in its item as a decision, with who decided and when, beside the text that states the answer; the item grows by a few lines for each, which it keeps

### Non-goals

#### Definitions in the industry

- **Wiegers**: the business requirements include the scope and its exclusions
- **Cockburn**: the in/out list, a table of topics, each marked in or out of scope

#### Differences with our approach

- **Tracing**
  - Ours: a ProductNonGoal comes from an Origin, and nothing is downstream of it
  - Wiegers and Cockburn: the exclusions and the out topics bound the scope; neither says how they are traced

#### Caveats

1. A use case that does what a ProductNonGoal excludes is found by review, not by a link

### Requirements

#### Definitions in the industry

- **Wiegers**: requirements have levels: business, user, and functional, plus nonfunctional ones
- **RUP**: special requirements belong to one use case; the Supplementary Specifications hold "the system requirements that are not readily captured in the use cases". An interface requirement names an external item that the system must interact with, and the constraints on that interaction
- **Use-Case 2.0**: special requirements belong to one use case; system-wide requirements apply to all, in the supporting information

#### Differences with our approach

- **Levels or scope**
  - Ours: by scope. A UCRequirement holds in one use case, a ProductRequirement anywhere
  - Wiegers: by level, from business to functional. The RUP and Use-Case 2.0: by scope, as ours
- **Promotion**
  - Ours: a UCRequirement becomes a ProductRequirement when a second use case needs it
  - No source has this rule
- **What the product needs from an external system**
  - Ours: a ProductRequirement
  - The RUP: an interface requirement

#### Caveats

1. Wiegers' "user requirement" is not our UCRequirement. His is a goal or task of a user, which is closer to our use case

### Business rules

#### Definitions in the industry

- **Wiegers**: "A policy, guideline, standard, regulation, or computational formula that defines or constrains some aspect of the business."
- **RUP**: "A declaration of policy or condition that must be satisfied within the business."
- **Larman**: "Domain rules dictate how a domain or business may operate. They are not requirements of any one application." He records each rule with its source and how likely it is to change
- **Cockburn**: business rules are outside the use cases, and "The business rules get documented because the system must enforce them on behalf of the stakeholders."

#### Differences with our approach

- **Where they live**
  - Ours: global, referred to by ID from use cases
  - The same in Larman, the RUP, Wiegers, and Cockburn: outside the use cases
- **How they reach the behaviour**
  - Ours: directly, when the text of a use case, a path, or an action step fully states the enforcement; otherwise through a Requirement, never both
  - The sources say a rule is a source of requirements. None of them names this choice

#### Caveats

1. A BusinessRule is normative but is not a Requirement, as in Larman, the RUP, and Wiegers. A Requirement derived from it is

### Levels of the hub

#### Definitions in the industry

- **RUP**: "traceability is the ability to trace a project element to other related project elements, especially those related to requirements": the types of requirements, the elements of the analysis and design models, and the tests; one purpose is to verify that the implementation fulfils all requirements
- **arc42**: a black box may list its "Fulfilled requirements (if you need traceability to requirements)"

#### Differences with our approach

- **Direction**
  - Ours: each level links the one under it alone: a product its deliverables, a deliverable its projects; a project links no deliverable and no product
  - The RUP: requirements traced to the elements of design and of the implementation
- **Grain**
  - Ours: product, deliverable, project; no requirement links a component
  - arc42: a requirement may be traced to a building block

#### Caveats

1. Which project implements a use case is not stated, only reached: its channels, the deliverables of `deliverables.md` that provide them, and their `built_from`
2. A change of a project cannot tell from its specification which requirements it touches; the review of the change asks the product
