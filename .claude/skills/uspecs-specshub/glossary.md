# Glossary

The top-level words of SpecsHub, for a reader of the skill and of a specification; the elements, their fields, and their rules are in [the MetaModel](metamodel/README.md).

## Specifications Hub

### SpecsHub

The typed language of a specifications hub, for the specifications of products and of the software projects that implement them: every item follows the template of its type, and a checker verifies it ([SKILL.md](SKILL.md)).

### Specification

A list of [SpecificationItems](metamodel/SpecificationItem.md) and of specifications, of one of its kinds ([Specification](metamodel/Specification.md)): a product specification, a folder whose `_index.md` holds a [ProductSpecification](metamodel/ProductSpecification.md), with its items in the folders of the format ([Recognize a specification](SKILL.md#recognize-a-specification)); a project specification, a [ProjectSpecification](metamodel/ProjectSpecification.md); a deliverable, one file, a [Deliverable](metamodel/Deliverable.md); the Library, a [LibrarySpecification](metamodel/LibrarySpecification.md); and a specifications hub, which holds the others.

### Specifications hub

A collection of specifications: the products, the deliverables they run on, the projects that build them, and what they share, at the paths that `.specshub/hub.yml` gives; a specification of specifications, which links each level to the one under it alone ([SpecificationsHub](metamodel/SpecificationsHub.md)).

### Library

What the products and the projects of a specifications hub share, each taking only the rule sets it names: the rules of their specifications and of their code, and the design systems of their channels, at the folder that `library:` of `.specshub/hub.yml` names ([LibrarySpecification](metamodel/LibrarySpecification.md)); not the deliverable kind `library`, a library of code released on its own.

### Rule set

A folder of rules of one kind, which a product or a project takes whole by naming it: a ProductSpecRuleSet, a ProjectSpecRuleSet, or a CodeRuleSet, of the Library, or the own one of a product or a project, in its folder ([RuleSet](metamodel/RuleSet.md)).

### Agent rule

A rule for agents that a specifications hub adds, about a specification or about code, which an agent applies when it writes and checks when it reads, as no tool does: a ProductSpecRule, a ProjectSpecRule, or a CodeRule, each in a rule set ([AgentRule](metamodel/AgentRule.md)); not a rule of the format, and not a business rule of a product.

### Deliverable

What is delivered and runs, or is installed, as a container of C4 is, e.g. a server app, a web app, or a library released on its own: a product runs on deliverables, and a deliverable is built from projects and names no product, so several products can run on one ([Deliverable](metamodel/Deliverable.md)). Its specification is one file of the hub, with no items.

### Root of a hub

The folder with `.specshub/`, `.uspecs/` before 0.24, where people and agents work on products and on the software projects that implement them: the specifications of the hub; the code repositories of `.specshub/repos.yml`, mounted in it; and the code of its own, if any; a repository may hold several hubs, each named once.

### MetaModel

The types of SpecsHub, `metamodel/` of the skill: each element a file with its fields and its rules, the rules across the elements in `rules/`, and every item of a specification an instance of one of its elements; not the [Model](metamodel/Model.md) of a product, which holds the model elements that its contexts share ([the MetaModel](metamodel/README.md)).

### Checker

`scripts/uspecs.py` of the skill: it checks a specification against the rules that the tool checks, writes what is derived, prints the MetaModel of kinds of item by `uspecs.py metamodel`, lists and finds items, and reserves IDs; by `uspecs.py skill`, it checks the skill itself ([Verify](SKILL.md#verify)).

## Items and IDs

### Numbered item

An item whose ID is the prefix of its type, any segments, and a number unique in the product specification, e.g. `UC-12`, `BR-4`, `R-POS-1`: a UseCase, a BusinessRule, a ProductRequirement, an AccessRule, a ProductGoal, a ProductNonGoal, a Knowledge item, or a Scenario, see [Prefixes](metamodel/TraceableItem.md#prefixes). A new one takes its number from `uspecs.py reserve` of the checker, see [Reserve IDs](SKILL.md#reserve-ids). An Origin and a DesignItem are named, not numbered; a part of a use case, a UCRequirement, a grant, and a rule of an element are numbered within their item, e.g. `UC-12-R1`, `AR-1-1`, `Order-BR-2`, and take no reserved number.

### Series

The numbered items whose IDs differ only in their number, named by the rest of the ID: `UC` for UC-1, UC-2, and on, and `R-POS` for R-POS-1 and on, apart from `R` for R-37. A product specification has a counter per series, keyed by the name of its hub and its ID, e.g. `shop/ordering/UC`, from which `uspecs.py reserve` takes the next numbers.

A ProductRequirement on the architecture takes the series `R-ARCH`, and one on the UI and UX `R-UX`, in the groups Architecture and UI and UX of `normative/_index.md`, unless the person asks for others, though its source has an ID of its own, e.g. R-QR-9 of a PRD, which stays in the `part` of its upstream, see [Requirement-BR-2](metamodel/Requirement.md#requirement-br-2-a-requirement-taken-from-a-document-keeps-its-reference-to-it): the series of a PRD names a requirement by the part of the PRD that lists it, which would misname one that holds across the product. It is a convention, which the checker does not read.

### Spec path

Where an item or a component of the code is described, its `spec_path`: the path of its file, from the folder of its specification, that of its product, of its project, or of the Library, e.g. `contexts/payments/uc/UC-12.md`; that of a deliverable, which is one file, is the name of that file, e.g. `order-server.md`; that of a component is the file of its subsystem or of its project, which has its line, e.g. `subsystems/payments.md`, not a path of its code, which its `paths` are. The qualified ID says which item it is, and the spec path where: the items of one file, such as a use case and its requirements, have one spec path, and their IDs tell them apart. No item writes it, as it follows from where its file is, and nothing refers to an item by it, as it changes when the file moves; what lists items for people to read, such as the plan of a change, shows it beside the ID.

### More decided

The order of the statuses, from the most decided: `approved`, `proposed`, `deferred`, `rejected`. No item references one less decided than itself, e.g. an approved use case a proposed rule; only an approved item may rest on a proposed Knowledge item, an assumption made knowingly ([SpecificationItem-BR-13](metamodel/SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself)), see [the order of ItemStatus](metamodel/EnumTypes.md#the-order-of-itemstatus).

## Tracing

### Link

A typed relation between two [TraceableItems](metamodel/TraceableItem.md), of one of the types below, from "sources" to "supported by". It is written once, as an Upstream of its downstream item; two are written otherwise, "references" as the use case of a ReferenceStep, and "supported by" as `supports` of an InteractionContext. Its type is not written: it is the label of the arrow that joins the types of the two items in [Tracing](metamodel/TraceableItem.md#tracing). Naming a LanguageItem, such as the primary actor or a channel, is not a link.

### Upstream, downstream

The two ends of a link: upstream is the source, downstream what follows from it. A link reads, and is drawn, from upstream to downstream.

### Sources

An Origin sources an item that rests on it: a Stakeholder who asked for it or stated it, or an ExternalSpec that states it, in the `part` that the upstream names. The item names the first source that states it, and another one only where that corrects it or makes it precise ([Upstream-BR-3](metamodel/Upstream.md#upstream-br-3-an-item-names-as-upstreams-the-sources-it-rests-on)); where the item departs from its source, it says so ([Upstream-BR-4](metamodel/Upstream.md#upstream-br-4-a-contradiction-with-a-source-is-stated)). It says where an item comes from, not who wrote it into the specification.

### Derives

An item derives the items that are there for it, which name it as an upstream: a ProductGoal the use cases and the Normative items that serve it, see [Derivation](#derivation), and a BusinessRule the items of [ProductNormative](#productnormative) that enforce it, e.g. the entity grant that enforces "Only a manager voids a paid bill". What a goal derives [reaches](#reaches-a-goal) it, and so does what follows from that, at any distance.

### Refined by

A ProductRequirement is refined by a narrower requirement, a ProductRequirement or a UCRequirement, which states a part of it more precisely and names it as an upstream; and a ProductGoal by a narrower ProductGoal, its sub-goal, see [Refinement](#refinement). A refinement of a requirement reaches the goal that its requirement reaches, and what reaches a sub-goal reaches the goal over it.

### Applies at

A Normative item applies at the Behavior that enforces it or meets it, a use case, a path, or a step, and a Knowledge item at the Behavior or the Normative item that relies on it. The item downstream names it as an upstream, a step in parentheses at its end. Two apply without being written: a default entity grant at a step that requests what it enables, and a ChannelGrant at a use case that names its channel.

### Verified by

An item is verified by the Scenario that is to show that it holds, and that names it as an upstream, a tag of it: a Normative item, a path, or a step. No Scenario names a use case whole, which is verified through its parts. It says which Scenario is to verify the item, not that the Scenario passed, see [Verified](#verified). A Scenario does not [use](#uses) what it verifies. An item that no Scenario verifies writes how far it is itself, see [Implemented](#implemented). Which items need one: [BR-5](rules/BR-5.md), [BR-6](rules/BR-6.md).

### References

A ReferenceStep references the use case that it runs. It is written as the use case of the step, not as an upstream.

### Supported by

An ActionStep is supported by the InteractionContext where it is done. It is written in `supports` of the InteractionContext, not as an upstream of it.

### ProductNormative

The Normative items that the product decides: the Requirements, the AccessRules, the entity grants, and the channel grants, every Normative item but a BusinessRule. A BusinessRule derives them, and each must [reach a goal](#reaches-a-goal), where a rule only may name one. It is a group of [Tracing](metamodel/TraceableItem.md#tracing), inside its group Normative, and no type, see [ProductNormative](metamodel/ProductNormative.md).

### VerifiableBehavior

The parts of a use case that a VerificationCase verifies: its paths and their steps, every Behavior but a UseCase. A use case is verified through them alone, see [Verified](#verified). It is a group of [Tracing](metamodel/TraceableItem.md#tracing), inside its group Behavior, and no type, see [VerifiableBehavior](metamodel/VerifiableBehavior.md).

### Reaches a goal

An item reaches a ProductGoal when one is upstream of it at any distance, e.g. the goal of the rule that it derives from, or when an item that reaches one [uses](#uses) it; a requirement reaches the goal of the requirement that it refines, a path, a step, and a UCRequirement that of their use case, and an AccessRule that of its entity grants. Every item of ProductNormative reaches one, whatever its status ([TraceableItem-BR-4](metamodel/TraceableItem.md#traceableitem-br-4-every-item-of-productnormative-reaches-a-goal)); a use case names one itself, or a ProductRequirement that has one upstream of it ([UseCase-BR-20](metamodel/UseCase.md#usecase-br-20-it-reaches-a-goal)); a BusinessRule may.

### Uses

An item uses each item that it is downstream of by a link, e.g. a use case the rule that applies at it; a VerificationCase does not use what it verifies. The use by a deferred or a rejected item counts only for an item as little decided as it. An item that nothing uses is unused; the checker says nothing of it.

### Business rule or requirement

Both are Normative, and their links are alike: each has a source, may name a goal, applies at behaviours, and may be verified. What they say tells them apart, by one question: would it still hold if the business ran without this product? It would for a BusinessRule, e.g. "A bill is paid only once", which the product enforces and does not decide; it would not for a Requirement, e.g. "The app shows the menu within 2 seconds", a "shall" on the product. A requirement must reach a goal, and must have a VerificationCase once approved, where a rule may; and a rule derives a requirement, never the reverse.

## Goals

What someone wants has two dimensions, which do not depend on each other: what it is, an output, an outcome, or an impact, and who wants it, its [goal origin](#goal-origin). A goal that the product declines is a [non-goal](#non-goal). How to write them: [Goals](guides/goals.md).

### Output, outcome, and impact

- Output: what we build and ship, e.g. a feature, an app, or a pipeline. It is done when it is released, whether or not anyone uses it
- Outcome: a change in what people do or experience, once they use the output. It is seen only after the release, and other outputs could bring it too
- Impact: what the outcomes change in the results of an organization, ours or a customer's, e.g. revenue, cost, or risk. It comes last, and depends on more than the product, e.g. on prices and competitors

| Output                    | Outcome                                                                  | Impact                                               |
| ------------------------- | ------------------------------------------------------------------------ | ---------------------------------------------------- |
| Guest checkout            | Fewer shoppers drop off at the account step                              | Higher conversion and revenue                        |
| Onboarding wizard         | New customers set up their first workspace without help from support     | Lower support cost, better retention                 |
| Split bill on the POS     | Waiters split a bill at the table in seconds                             | Faster table turnover, more covers per evening       |
| CI build caching          | Developers get feedback on a pull request within 10 minutes              | Shorter lead time, faster delivery                   |
| Self-serve data export    | People get their data without opening a ticket                           | Lower support cost, no fines for late answers        |

- Which one is it?
  - Is it finished the day we release it? An output
  - Can we see it in what people do or experience? An outcome
  - Is it a change in the results of an organization, e.g. its revenue, costs, or risks? An impact
- An output may be disguised as an outcome: "Shoppers can check out as guests" only restates the feature; "Shoppers who want no account finish their purchase" is the outcome
- A number does not make an outcome: "Publish 20 help articles" is an output; "Customers solve a problem without contacting support" is the outcome

### Goal origin

Who wants a goal: a [target group](#target-group), the business, engineering, or an authority, e.g. a lawmaker. It is narrower than an [Origin](metamodel/Origin.md), which is who or what any item comes from. A goal names it as an upstream, a [TargetGroup](metamodel/TargetGroup.md), a [Stakeholder](metamodel/Stakeholder.md) for the business or for engineering, or an [ExternalSpec](metamodel/ExternalSpec.md) of the kind `regulation` for an authority, once it is known; until then the document that states the goal is enough, as who wants it is never guessed.

Each of them can want an outcome or an impact, and an output too, which is then a requirement of that origin:

| Who wants it   | Output                 | Outcome                                                | Impact                                      |
| -------------- | ---------------------- | ------------------------------------------------------ | ------------------------------------------- |
| A target group | "An onboarding wizard" | "Set up our first workspace without help from support" | "Less working time lost when a team starts" |
| The business   | "A referral program"   | "Customers invite other teams"                         | "A lower cost of winning a customer"        |
| Engineering    | "CI build caching"     | "Feedback on a pull request within 10 minutes"         | "Shorter lead time"                         |

- A goal is told by its origin, e.g. a goal of a target group; there are no kinds of goals
- A document where a goal is written, e.g. an earlier specification, is no goal origin: it says where the goal is written, not who wants it
- An authority mostly wants an outcome, e.g. a lawmaker that "People have their personal data deleted when they ask"

### Target group

A group of people that the product is for, described without the product, e.g. "People who buy online"; a [TargetGroup](metamodel/TargetGroup.md).

- It is chosen before the product is designed, and what it wants is there whether or not the product exists
- What it wants is recorded as it wants it, a feature too: it is evidence, not our decision
- Its people need not use the product themselves, e.g. a buyer who decides for a whole team
- The ideal customer profile is the target group of customers that the product fits best, and whose wants come first, e.g. "Online shops with under 50 employees and no IT staff"
- A user differs: people are users only once there is a product to use, and so does a [Role](metamodel/Role.md), the people who use the product in one way

### Goal

A desired outcome or impact, stated without saying how it is reached.

- Also called a product goal, as it is a goal of a product; its type is [ProductGoal](metamodel/ProductGoal.md)
- A goal says what should be; a fact about the world, which holds whatever we want, is no goal but [Knowledge](metamodel/Knowledge.md), e.g. "A shopper has an email address"
- A desired output is no goal: it is a requirement, with the same origin, as it says what the product must have; a use case is our design of how people use it, which serves the same goal and names the requirement
- When people want a feature, asking why leads to the goal behind it, e.g. from "Guest checkout" to "Shoppers who want no account finish their purchase"
- Asking why leads to the goals that it [refines](#refinement); asking how leads to the goals that refine it, and finally to what it [derives](#derivation)
- The test: does it say what changes for people or for the business? If it says what the product does or has, it is a requirement, e.g. "A shopper buys without an account"
- It can be measured: one can tell whether it is reached, for an outcome from what people do or feel, for an impact from the results of the organization. Its text gives a measure only when whoever wants it has one, or agreed to it, never one invented: a goal may start without one, as the problem has to be clear first. E.g. "New customers set up their first workspace in under 10 minutes" can be measured; "A best-in-class checkout" cannot
- E.g. "Shoppers who want no account finish their purchase" is a goal; "A shop in four languages" is a feature

### Refinement

An item is refined by a narrower item of its kind, which names it as an upstream, see [Refined by](#refined-by):

- A goal by a narrower goal, its sub-goal, which says how it is reached; the goal is the parent of its sub-goal
- A requirement by a narrower requirement, which states a part of it more precisely, e.g. "The shop shows its prices in the currency of the shopper" by "The shop offers the currencies that its owner has set"

An item that refines several of its kind names its main parent first: the first of them in its `upstreams` is the one that a tree that shows each item once has it under; the overview has a goal under each of its parents.

So a goal is refined by goals, a goal [derives](#derivation) requirements, and a requirement is refined by requirements. Of goals:

- An impact is refined by a narrower impact or by an outcome, and an outcome by a narrower outcome; never an outcome by an impact
- With what an outcome [derives](#derivation), it is the table of [Output, outcome, and impact](#output-outcome-and-impact) read from right to left:
  - Impact: "More revenue from the online shop"
    - Refined by an outcome: "More shoppers finish their purchase"
      - Refined by an outcome: "Fewer shoppers drop off at the account step"
        - Derives a requirement, the output: "Guest checkout"
- A sub-goal is a means to its parent, not always a part of it: an outcome is no part of an impact
- An impact refined by an outcome is a bet, not a deduction: we expect that more finished purchases bring more revenue, and smaller baskets or more returns may spoil it. So both stay goals, each of which can be measured: the outcome tells early whether the product works, the impact later whether the bet was right
- A goal can have several parents: "New customers set up their first workspace without help from support" serves both a lower support cost and better retention
- Allowed, never required: most products need a few goals side by side, and a deep tree invites sorting the goals rather than deciding them

### Derivation

An item derives the items that are there for it, which name it as an upstream, see [Derives](#derives):

- A goal derives the requirements and the use cases that serve it; it is mostly an outcome that derives them, and the requirements are the outputs
- A business rule derives the requirements that enforce it, e.g. "An order is paid only once" derives "The shop refuses a second payment of an order"

What is derived serves its upstream. A scenario does not: it checks a use case or a requirement, which is verified by it, not derived.

What a person or another system must do so that a goal is reached, e.g. "The staff of the shop keep its prices up to date", is not derived either: the product cannot enforce it, so it is recorded as [Knowledge](metamodel/Knowledge.md), a fact that the product relies on.

### Non-goal

An outcome or an impact that someone could reasonably expect of the product, and that it deliberately does not pursue, e.g. "Payment in instalments" of an online shop. The test: would someone on the team argue for including it? What the product cannot do yet is none, unless someone decided it. Its type is [ProductNonGoal](metamodel/ProductNonGoal.md).

## Implementation and verification

### Verification

Evaluating the product to determine whether it satisfies the specification on which it was based: "Are we building the product right?" (after Wiegers).

### Progress

How far an item is implemented: `implemented`, then `verified`, and `partly` for a use case or a goal of which only some is; none means that it is not implemented, or that nobody has said. A Scenario writes it as a flag, the tag `@implemented` or `@verified` after its status; an item that no Scenario verifies writes it as a field, `- progress:` ([TraceableItem-BR-5](metamodel/TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it)); of a use case with Scenarios, a Journey, and a goal it follows from others, and is never written, see [Implemented](#implemented) and [Verified](#verified). `uspecs.py stale` lists what changed since it was written, to check again.

### Implemented

A [Scenario](metamodel/Scenario.md) is implemented when the code it needs and its tests are written, and whoever wrote it flags it `@implemented` ([Scenario-BR-8](metamodel/Scenario.md#scenario-br-8-whoever-implements-it-flags-it-implemented-and-quality-assurance-verified)). An item that no Scenario verifies, a requirement on the architecture, a use case with no Scenario, or a screen, writes it itself, `- progress: implemented` ([TraceableItem-BR-5](metamodel/TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it)). A use case with Scenarios is when each of its paths has one, and all of them are, and a goal when its use cases and its sub-goals are, see `progress` of [UseCase](metamodel/UseCase.md) and [ProductGoal](metamodel/ProductGoal.md).

### Verified

An item is verified when every Scenario directly downstream of it passes, flagged `@verified` by quality assurance, who saw it hold on the real product; or, with no Scenario, when it writes `- progress: verified` itself, as someone checked it, by inspection, analysis, or demonstration, which the commit says ([TraceableItem-BR-5](metamodel/TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it)). A Scenario counts for the item that it names alone: not for an item linked to that one, not for the use case of a path, and not for the path of a step, whose Scenarios do not show that the steps work in sequence. An item with parts is verified only when each of its parts is too, a deferred and a rejected one not counted: a use case with Scenarios, which none names whole, when its paths, their steps, and its UCRequirements are; and a use case with no Scenario writes `verified` only once each of its UCRequirements writes it, and `implemented` only once each is implemented at least. The link "verified by" says which Scenarios are to verify an item, not that they passed. Which items need one: [BR-5](rules/BR-5.md), [BR-6](rules/BR-6.md).

## Semantic problems

### Semantic problem

A semantic problem is a problem with the meaning of a specification, not with its form: what it says is contradictory, unclear, or missing.

SpecsHub handles four kinds, told apart by the statements at fault: two, a [contradiction](#contradiction); one, an [ambiguity](#ambiguity) or a [vagueness](#vagueness); none, a [gap](#gap). Each has its evidence, and what has no evidence is none of them. One that the sources do not settle is an [open question](#open-question) of its kind ([BR-32](rules/BR-32.md)).

SpecsHub does not handle two more, which take checking of facts, outside the specification: an [uncertainty](#uncertainty), and a [contradiction with a source](#contradiction-with-a-source) that the item does not state. They are semantic problems all the same: no check and no review looks for them, as neither reads the sources, no open question has them as its kind, and a specification that passes its check may hold them. Whoever writes a Normative item from a source states what it departs from ([Upstream-BR-4](metamodel/Upstream.md#upstream-br-4-a-contradiction-with-a-source-is-stated)), which is what keeps the second one out.

Not a semantic problem: a behaviour stated twice in the same sense, which is removed ([BR-7](rules/BR-7.md)); a clear statement that the code does not do, which is not [implemented](#implemented); and what the MetaModel cannot express, a [gap of the model](#gap-of-the-model).

### Contradiction

Two statements of the specification that hold in the same situation, and that the product cannot both satisfy: two items, or two parts of one item.

- Evidence: both statements, and the situation in which both hold
- Example: "A closed bill never changes", and "The manager corrects the tip of a closed bill"
- Not one: a general statement and an exception that it names; a statement and its source, a [contradiction with a source](#contradiction-with-a-source); two sources that disagree, or one that contradicts itself, where nothing settles which counts, a [gap](#gap), as no statement says yet what the product does

### Ambiguity

A statement with two readings or more that lead to different products.

- Evidence: two readings, and what the product does differently by each
- Example: "The guest sees the last order": the latest one, or the final one of the bill
- Not one: two readings that lead to the same product

### Vagueness

A statement with one reading that does not say where the line is between a product that satisfies it and one that does not.

- Evidence: a result that one reader would pass and another would fail
- Example: "The menu opens fast": 2 seconds may pass or fail
- Not one: a choice left open on purpose, which the item says

### Gap

A situation that will occur, and for which no statement says what the product does, or a value that the product needs and that no statement gives.

- Evidence: the situation, or the value
- Example: a guest pays while the waiter adds a dish to the same bill, and no item says which of the two wins
- Not one: a detail left to the design or to the code, as nearly every requirement leaves some; or a situation that the specification rules out

### Uncertainty

Not handled by SpecsHub. A clear statement that nothing supports, neither a source nor a Stakeholder: a guess written as a fact. Whoever proposes and approves the item answers for it.

- Example: "A QR code expires after 24 hours", where the PRD says only that it expires, and nobody decided the 24 hours

### Contradiction with a source

A statement of the specification and the source it names, which cannot both hold. The specification itself has one meaning, and can be built from; only the source, once read, shows it.

- Stated, in `contradicts` of the upstream of a [Normative](metamodel/Normative.md) item, it is a decision, approved with its item, and no semantic problem
- Not stated, it is a semantic problem, not handled by SpecsHub
- Example: "A QR code expires after 12 hours", where the PRD it names says 24

### Gap of the model

What the [MetaModel](#metamodel) cannot express, though the source says it: a fault of SpecsHub, not of the specification, noted in `.coverage.md`, see [Gaps of the model](guides/gaps.md). Always called by its full name.

## Open questions

### Open question

A [semantic problem](#semantic-problem) that the sources do not settle, asked of whoever answers it: a GitHub alert in the item whose text its answer would change, its ID and the question on the first line, then its owner, kind, [severity](#severity), the quote of the specification it is about, the problem, and a proposed answer, if any ([BR-1](rules/BR-1.md), [BR-23](rules/BR-23.md)). It is named by an ID of the series `Q` of its product, e.g. `Q-12`, reserved as the IDs of items are, though it is no item: it has no file, no status, and no upstreams.

- Example: `> [!WARNING]`, then `> **Q-2**: how is the tip of a table split between its waiters?`, then its fields
- Not one: an [issue](metamodel/Issue.md) of a project, a problem of the code, which says what would fix it

### Severity

How soon an open question is to be answered, or how much an [issue](metamodel/Issue.md) of a project harms, a `Severity` of the [enum types](metamodel/EnumTypes.md); of an open question: `high`, it is answered first, as its answer may change much of the item, or other items; `medium`, next; `low`, last, a detail. It does not say whether the item can be built: nothing is built from an item with an open question, whatever its severity ([SpecificationItem-BR-12](metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question)). Its alert shows it: `[!CAUTION]` for `high`, `[!WARNING]` for the others.

### Decision

An open question answered: the text of its item is changed to the answer, and the question becomes a `[!NOTE]` under the same ID, with who decided it, when, and the decision, as the record of them ([BR-3](rules/BR-3.md)); one that an agent took from the sources says `agent`, and names them, until a person confirms it. A decision with no question before it gets no record, as the text of the item says it.
