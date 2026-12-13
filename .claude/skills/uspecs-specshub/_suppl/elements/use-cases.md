# Elements: Use cases

The use case, its definitions in the industry, its structure per source, and how ours differs. See the [elements](README.md) for how they are compared.

## Use Case

### Definitions in the industry

The most detailed ones. The first three are also in [industry/glossary.md](../industry/glossary.md), with the other sources.

- **Cockburn**: "A use case expresses a contract between the stakeholders of a system about its behavior. It describes the system's behavior and interactions under various conditions as it responds to a request on behalf of the stakeholders, the primary actor, showing how the primary actor's goal gets delivered or fails. The use case collects together the scenarios related to the primary actor's goal."
  - What it adds: a contract with all stakeholders, not only with the actor, and the failures as part of the use case
- **RUP**: "A use case defines a set of use-case instances, where each instance is a sequence of actions a system performs that yields an observable result of value to a particular actor."
  - What it adds: a measure of size. The result of value keeps a use case from being too small, and the one actor keeps it from growing too large
- **Wiegers**: "A description of a set of logically related possible interactions between an actor and a system that results in an outcome that provides value to the actor. Can encompass multiple scenarios."
  - What it adds: a level. A use case is a user requirement, and the functional requirements are derived from it
- **Use-Case 2.0**: "A use case is all the ways of using a system to achieve a particular goal for a particular user."
  - What it adds: a unit of delivery. A use case is built slice by slice, and its test cases are "the most important part of a use case's description"

Our definition takes the goal from Cockburn and the result of value from the RUP. Use-Case 2.0 is the closest in its words: all the ways, which we call paths, to one goal of one user.

### Structure per source

What each source puts in a use case, in its own order and with its own names. A marker such as `+` or "(optional)" is shown only where the source states it.

#### Cockburn

The fully dressed template, Use Case 7 in [the draft of the book](https://kurzy.kpi.fei.tuke.sk/zsi/resources/CockburnBookDraft.pdf); see also [the Cockburn note](../industry/cockburn-use-cases-2000.md#parts-of-a-fully-dressed-use-case). He also names other formats: the casual form, the one-column and two-column tables, the RUP style, and the if-statement, Occam, and diagram styles. A brief or a casual use case keeps only the name and some prose.

| Part                                | Meaning                                                                                                                                                                          |
| ----------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Name                                | The goal, as a short active verb phrase                                                                                                                                          |
| Context of use (optional)           | A longer statement of the goal, and its normal occurrence conditions                                                                                                             |
| Scope                               | The design scope: which system is considered black-box under design                                                                                                              |
| Level                               | Summary, user goal, or subfunction                                                                                                                                               |
| Primary actor                       | A role name, or a description                                                                                                                                                    |
| Stakeholders and interests          | The stakeholders and their key interests in the use case                                                                                                                         |
| Precondition                        | What is expected to be the state of the world already                                                                                                                            |
| Minimal guarantees                  | How the interests are protected under all exits                                                                                                                                  |
| Success guarantees                  | The state of the world if the goal succeeds                                                                                                                                      |
| Trigger                             | What starts the use case; it may be a time event                                                                                                                                 |
| Main success scenario               | The steps from the trigger to the delivery of the goal, and any cleanup after; 3 to 9 steps, each about one actor                                                                |
| Extensions                          | One at a time, each tied to the step it alters: the step, the condition, and an action or a sub use case. It ends back in the main success scenario, in success, or in failure   |
| Technology and data variations list | Per step, the variations that will cause an eventual bifurcation in the scenario                                                                                                 |
| Related information                 | Whatever the project needs; in his examples priority, response time, frequency of use, channel to primary actor, secondary actors, channels to secondary actors, and open issues |

Two relations to other use cases: a step can name a sub use case, and an extension use case interrupts a base use case on a condition.

#### Larman

"The usecases.org format", from chapter 6 of the second edition. He adds that "Sections may be added and removed; heading names may change." Optional preface elements may come before the main success scenario, and other header material goes to the end.

| Part                                | Meaning                                                                                         |
| ----------------------------------- | ----------------------------------------------------------------------------------------------- |
| Name                                | With an ID, such as "Use Case UC1: Process Sale"                                                |
| Primary actor                       | The principal actor that calls on the system to fulfil a goal                                   |
| Stakeholders and interests          | The list that "suggests and bounds what the system must do"                                     |
| Preconditions                       | What is assumed true before a scenario begins; not tested within the use case                   |
| Success guarantee (postconditions)  | What holds after the main success scenario or another path that succeeds                        |
| Main success scenario (basic flow)  | The typical path; step one is the trigger, and all conditions and branches go to the extensions |
| Extensions (alternative flows)      | All other scenarios, of success and of failure, in Cockburn's notation                          |
| Special requirements                | The qualities and constraints of this use case                                                  |
| Technology and data variations list | A variation in how something is done, not in what is done                                       |
| Frequency of occurrence             | How often it happens                                                                            |
| Open issues                         | The questions still to answer                                                                   |

The main success scenario can also be written in two columns, the action of the actor and the response of the system. The example of this edition has no Scope, Level, Trigger, or Minimal guarantee.

#### RUP

The properties of the Use Case artifact, from [the RUP of 2001](https://cin.ufpe.br/~if682/RUP/process/artifact/ar_uc.htm), with the flow of events as [the use case guideline](https://cin.ufpe.br/~if682/RUP/process/modguide/md_uc.htm) describes it. The Use-Case Specification template holds the textual properties. How much of it a project writes is the project's choice; see also [the RUP note](../industry/rup-process-2006.md#properties-of-a-use-case).

| Part                      | Meaning                                                                                                                                                   |
| ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Name                      | The name of the use case                                                                                                                                  |
| Brief description         | The role and purpose of the use case                                                                                                                      |
| Flow of events            | What the system does in regard to the use case, not how it solves specific problems, in words that the customer understands; made of the next three parts |
| Basic flow                | What normally happens                                                                                                                                     |
| Alternative flows         | Detours, each with where it starts in the basic flow, its condition, and how the basic flow resumes or the use case ends                                  |
| Subflows                  | Parts of either flow, each done entirely or not at all                                                                                                    |
| Special requirements      | All requirements on the use case, such as non-functional ones, that the use-case model does not capture but design or implementation must take care of    |
| Preconditions (optional)  | A constraint on the system when the use case may start; not the event that starts it                                                                      |
| Postconditions (optional) | A constraint on the system when the use case has ended, true whichever flow ran                                                                           |
| Extension points          | The places in the flow of events where an extend relationship can insert behaviour                                                                        |
| Relationships             | Communicates-associations with actors, and include, generalization, and extend relationships with other use cases                                         |
| Activity diagrams         | The structure of the flow of events                                                                                                                       |
| Use-case diagrams         | The relationships of the use case                                                                                                                         |
| Other diagrams            | Any other illustration of the use case                                                                                                                    |

#### Wiegers

The template in Karl Wiegers and Joy Beatty, *Software Requirements*, third edition (Microsoft Press, 2013), chapter 8, Figure 8-3, printed p. 150 (PDF p. 183), checked in the PDF of the book. See also [the Wiegers and Beatty note](../industry/wiegers-requirements-2013.md). Page references below are to the book's printed pages.

| Part                             | Meaning |
| -------------------------------- | ------- |
| ID and Name                      | A unique identifier and a short name stating the user's goal, written as a verb followed by an object |
| Created By / Date Created        | The author and creation date |
| Primary Actor / Secondary Actors | The actor who initiates the use case and receives its main value, and the other people or systems that help it execute |
| Description                      | A brief account of the purpose and the interaction |
| Trigger                          | The event that initiates execution, separate from the preconditions |
| Preconditions                    | Prerequisites that must hold before execution can begin; the system should be able to test them |
| Postconditions                   | The system state after successful completion, including observable outcomes and internal state changes |
| Normal Flow                      | The main success scenario, as numbered steps identifying which actor or the system performs each action |
| Alternative Flows                | Other successful scenarios with the same business outcome, sometimes with variations; they branch from the normal flow and may rejoin it |
| Exceptions                       | Anticipated error conditions and how to handle them; recovery can allow execution to continue, or the use case can end without achieving its success conditions |
| Priority                         | The relative importance of the use case |
| Frequency of Use                 | How often the actors are expected to perform it |
| Business Rules                   | Identifiers of applicable rules, with their text maintained separately; indicate which part of the use case each rule affects (pp. 149, 157) |
| Other Information                | Additional requirements and context; the text identifies performance and other quality requirements, constraints, and external interface information as candidates for this section, eventually to be placed in the SRS or other requirements documentation (p. 160) |
| Assumptions                      | Conditions assumed to hold |

The authors identify ID and name, description, trigger, zero or more preconditions, one or more success postconditions, and the numbered actor-system interactions as the essential elements (p. 150). The complete template is a guide to elicitation, not a requirement to fill every field or to write every use case at the same depth. A short narrative can suffice; a fully dressed description is useful when complexity, risk, unfamiliar requirements, limited user access, testing needs, or remote collaboration call for more detail (pp. 149, 154-155).

Their labeling convention uses `UC-4` for the use case, `4.0` for its normal flow, `4.1` and `4.2` for alternative flows, and `4.0.E1` or `4.1.E2` for exceptions belonging to a particular flow (p. 151). This splits what Cockburn calls extensions into successful alternatives and error handling; an exception can still be recoverable (p. 152).

#### Use-Case 2.0

From [the guide of December 2011](https://businessanalystblog.squarespace.com/s/Use-Case2_0_Jan11.pdf), by Jacobson, Spence, and Bittner. "Each use case is described by 1) a use-case narrative that outlines its stories and 2) a set of test cases that complete the stories." The stories and the slices have no documents of their own.

| Part                 | Meaning                                                                                                                           |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Use-case narrative   | Outlines the stories, at one of four levels of detail: briefly described, bulleted outline, essential outline, or fully described |
| Basic flow           | The simplest way to achieve the goal; it is implemented first                                                                     |
| Alternative flows    | Other ways to achieve the goal, optional facilities, and the problems that can occur on the way; each can be added later          |
| Special requirements | Requirements that influence the stories, the choice of slices, and the test cases                                                 |
| Test cases           | "the most important part of a use case's description"; they define what it means to implement the use case                        |
| Properties           | Such as priority, release, size, and complexity                                                                                   |
| State                | Goal established, story structure understood, simplest story fulfilled, sufficient stories fulfilled, all stories fulfilled       |

Two concepts are built on it:

- **Story**: a thread through the use case, described by one or more flows, special requirements, and test cases. A story can be functional or non-functional
- **Use-case slice**: "one or more stories selected from a use case to form a work item that is of clear value to the customer". It runs through design, implementation, and test, and has its own states: scoped, prepared, analyzed, implemented, verified

The requirements that apply to all use cases are system-wide requirements, kept in the supporting information.

#### SysML 1.7

A use case is a UML model element on a use case diagram, from chapter 14 of [the specification](https://www.omg.org/spec/SysML/1.7/PDF). The specification defines no text for it.

| Part          | Meaning                                                                             |
| ------------- | ----------------------------------------------------------------------------------- |
| Use case      | A name, and optionally its extension points                                         |
| Subject       | The system, shown as a boundary                                                     |
| Actors        | Outside the subject, linked to the use case by communication paths                  |
| Relationships | Communication, include, extend, and generalization; an extend can carry a condition |

The behaviour is realized by other diagrams, such as activity, sequence, and state machine diagrams.

#### SysML 2.0

A use case definition is a kind of case definition, from section 7.25 of [the specification](https://www.omg.org/spec/SysML/2.0/Language/PDF).

| Part                    | Meaning                                                                                                                                                |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Subject                 | The system whose required behaviour it specifies                                                                                                       |
| Actor+                  | External actors, as parameters                                                                                                                         |
| Objective               | A requirement usage with a description: "The objective of the use case is to provide an observable result of value to one or more of its actors."      |
| Body                    | A sequence of interactions between the subject and the actors, modelled as messages between events                                                     |
| Include use case usages | Other use cases performed within it, in order; their subject is bound to the subject of the containing use case, and their actors are bound explicitly |

#### Adzic and arc42

Neither gives a use case a structure. Adzic works with specifications with examples instead, and arc42 only suggests a "tabular use-case format" for the overview of the requirements.

### Differences with our approach

- **Requirement or not**
  - Ours: a use case is a Behavior, not a Requirement. A Requirement is a "shall" statement
  - Cockburn: use cases "really are requirements". The RUP tracks a use case as a requirement. Wiegers: a use case is a user requirement
  - In content the MetaModel follows the school of Cockburn and the RUP, since the functional behaviour is in the steps. Only the name differs
- **Primary actor**
  - Ours: a Role with a goal. An ExternalSystem or a Timer acts only in a step
  - Cockburn: the stakeholder who calls on the system to deliver a goal. Larman: "Be suspicious if no primary actors are external computer systems"
  - Wiegers and Beatty: actors can be people, other software systems, or hardware devices; the primary actor initiates the use case and derives its main value, while secondary actors help it execute (pp. 147-148)
- **Where it belongs**
  - Ours: one context. A goal that changes state in several contexts is a Journey, at product level
  - The industry has no such rule. Cockburn's design scope is the boundary of the system, not of a model inside it
- **Journey**
  - Ours: defined by the contexts it crosses. Its steps include use cases
  - Cockburn: a summary use case is defined by the size of its goal, not by contexts. A step that names another use case calls it as a sub use case
  - Wiegers and Beatty: UML include relationships capture shared functionality, and a larger "macro" use case can describe performing named use cases in sequence; each one's postconditions must satisfy the next one's preconditions (pp. 155-156)
  - The RUP and SysML 1.7: a use case includes another by a relationship. SysML 2.0 is close to ours: included use cases are performed in order within the body
- **Path**
  - Ours: Path, the main success scenario or an extension
  - Cockburn: scenario. The RUP: a use-case instance is one specific flow of events, described as a basic flow and alternative flows. Use-Case 2.0: a story, a thread through one or more flows
- **Extensions**
  - Ours: one type, anchored at a step, a range of steps, or any step
  - Wiegers and Beatty: alternative flows are other success scenarios; exceptions describe error conditions and recovery or termination. The normal flow identifies where each branch can occur (pp. 152-153)
  - The RUP: alternative flows and subflows
- **Trigger**
  - Ours: no Trigger. The first step is what starts the use case; when no Role starts it, its actor is a Timer, an ExternalSystem, or the system
  - Larman, the closest: no Trigger field, and step one is the trigger. When looking for actors, he asks whether "time" is an actor, because the system responds to a time event
  - Cockburn: a Trigger field, which may be a time event
  - The RUP: an actor signals the system, or the system gets a time event; a precondition is not that event
  - Wiegers and Beatty: a separate Trigger field; detecting it prompts the system to check the preconditions before execution can begin (pp. 150-151)
- **Preconditions**
  - Ours: what must already be true
  - Larman: assumed true and not tested within the use case. Wiegers and Beatty: the system should be able to test every precondition, and execution cannot begin if any is unsatisfied; the trigger is separate (p. 151)
- **Minimal guarantee**
  - Ours and Cockburn: what holds after any path, including failures
  - Larman: none. The RUP: a postcondition must hold whichever flow ran, so it covers failure too
  - Wiegers and Beatty: postconditions describe successful completion only; exceptions describe recovery or unsuccessful termination, with no separate minimal guarantee field (pp. 150-152)
- **UCRequirement and ProductRequirement**
  - Ours: a UCRequirement is a "shall" statement at the use case, a path, or an action step. A ProductRequirement can apply anywhere
  - Special requirements in Larman, the RUP, and Use-Case 2.0: the requirements on one use case that its flow does not state, mostly qualities and constraints. A UCRequirement can also be functional, and can be anchored below the use case
  - Wiegers and Beatty: Other Information holds additional qualities, constraints, and interface information. Derive any functional requirements that the use case leaves unstated, avoid duplicating behavior already clear in its steps, and cross-reference requirements shared by several use cases (pp. 160-163)
  - The requirements for all use cases: the Supplementary Specifications of the RUP, the system-wide requirements of Use-Case 2.0. Ours: ProductRequirement
- **Business rules**
  - Ours: refer to separately maintained BusinessRules by ID
  - Wiegers and Beatty: the same approach, also indicating which part each rule affects. Rules can constrain actors and preconditions or influence individual flow steps (pp. 149, 156-157)
- **Channel**
  - Ours: `channels: Channel+`, a required field: the channels of the product that the use case runs on, for all its actors, where they act or where it shows its outcome. A channel is a medium the product provides, and a version of an API is a part of it, not a channel of its own. See [Channel](product.md#channel)
  - Cockburn: "Channel to primary actor" and "Channels to Secondary Actors", kept apart, as related information in his examples, where a channel is the medium, such as a browser or a mail system, whoever owns it. No other source has it
- **Parts we do not have**
  - Stakeholders and interests (Cockburn, Larman): the list that "suggests and bounds what the system must do". Ours has the Stakeholder as an Origin that requests a use case, not as a part of it
  - Scope (Cockburn): replaced by the context
  - Brief description (RUP, Wiegers, the first level of detail in Use-Case 2.0)
  - Technology and data variations list (Cockburn, Larman)
  - Priority and frequency of use (Cockburn's examples, Larman, Wiegers, Use-Case 2.0)
  - Assumptions (Wiegers and Beatty): ours are Knowledge items at product level, see [Knowledge](product.md#knowledge); open issues (Cockburn's examples, Larman): ours are `// TODO` marks
  - Extension points (RUP, SysML 1.7)
  - Diagrams (RUP)
- **Depth**
  - Ours: no depth and no format. A use case is as long as its paths, and one with only a main success scenario is complete as written. An extension that is known but not written yet is marked `// TODO` in the use case
  - Cockburn: formats of rising precision, brief, casual, and fully dressed; how much to write is a choice of each project. The RUP: a project decides how far it goes. Use-Case 2.0: four levels of detail for the narrative
  - Wiegers and Beatty: casual, fully dressed, or anything between, with detail chosen per use case. Alternative flows may be deferred, but exceptions affecting an implemented flow must be handled (pp. 153-155)
  - Earlier drafts of this approach: full or short depth, "full depth for customer journeys and anything involving money or risk, short depth for configuration". Ours keeps that rule as a review guideline, not as a part of a use case
- **Goal level**
  - Ours: no goal level. A Journey is defined by the contexts it reaches, not by the size of its goal
  - Cockburn: summary, user goal, or subfunction. The test for a user goal: can the primary actor go away happy after having done this? Larman: the elementary business process; a subfunction gets a use case only when several user-goal use cases repeat it or need it
  - A specification tried with it used it for one use case only: of about ten use cases named in the steps of others, only "Build an order" failed the test. Ours keeps the test as a review guideline, not as a part of a use case
- **Verification and delivery**
  - Ours: each path and each UCRequirement has its own VerificationCases, the status rolls up to the use case, and it is delivered in slices of whole paths
  - Use-Case 2.0, the closest: test cases complete each use case, a slice is one or more stories with its own states, and the use case has states of its own, from "goal established" to "all stories fulfilled"
  - The RUP: test designers identify test cases from the flow of events. Adzic: examples that become executable specifications

### Caveats

1. Two words clash with Gherkin. Cockburn's scenario is our Path, while our Scenario is a Gherkin VerificationCase. A step of a use case is not a step of a Scenario either. A reader who knows Cockburn reads "scenario" the other way
2. Our model has no Story. Use-Case 2.0's story, a thread through a use case, is closest to our Path
3. In the RUP and SysML a use case is a model element. In Cockburn, Larman, Wiegers, and our model it is text. Use-Case 2.0 has both: the use case in a UML model, and its narrative in text
4. "Never the primary actor" for an ExternalSystem or a Timer is stricter than Cockburn, Larman, and Wiegers and Beatty. A use case that a system or time starts still needs a Role with a goal
5. A ReferenceStep names a use case, as Cockburn's sub use case does and as Wiegers and Beatty's macro use case names its use cases. It is not the UML include relationship between two use cases
6. Whether a goal is a use case or a Journey depends on the context map. A split or a merge of contexts can turn one into the other with no change in behaviour
7. "Slice" means less here than in Use-Case 2.0. There a slice can be thinner than a flow, "the first slice might just be the basic flow and one test case", and it runs through design, code, and tests. Here a slice is one or more whole paths



&nbsp;
