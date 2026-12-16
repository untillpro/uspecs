# Glossary

The top-level words of SpecsHub, for a reader of the skill and of a specification; the elements, their fields, and their rules are in [the MetaModel](metamodel/README.md).

## Specifications Hub

### SpecsHub

The typed language of a specifications hub, for the specifications of products and of the software projects that implement them: every item follows the template of its type, and a checker verifies it ([SKILL.md](SKILL.md)).

### Specification

A list of [SpecificationItems](metamodel/SpecificationItem.md) and of specifications, of one of its kinds ([Specification](metamodel/Specification.md)): a product specification, a folder whose `_index.md` holds a [ProductSpecification](metamodel/ProductSpecification.md), with its items in the folders of the format ([Recognize a specification](SKILL.md#recognize-a-specification)); a project specification, a [ProjectSpecification](metamodel/ProjectSpecification.md); the Library, a [LibrarySpecification](metamodel/LibrarySpecification.md); and a specifications hub, which holds the others.

### Specifications hub

A collection of specifications: the products, the deliverables they run on, the projects that build them, and what they share, at the paths that `.specshub/hub.yml` gives; a specification of specifications, which links each level to the one under it alone ([SpecificationsHub](metamodel/SpecificationsHub.md)).

### Library

What the products and the projects of a specifications hub share, each taking only the rule sets it names: the rules of their specifications and of their code, and the design systems of their channels, at the folder that `library:` of `.specshub/hub.yml` names ([LibrarySpecification](metamodel/LibrarySpecification.md)); not the deliverable kind `library`, a library of code released on its own.

### Rule set

A folder of rules of one kind, which a product or a project takes whole by naming it: a ProductSpecRuleSet, a ProjectSpecRuleSet, or a CodeRuleSet, of the Library, or the own one of a product or a project, in its folder ([RuleSet](metamodel/RuleSet.md)).

### Agent rule

A rule for agents that a specifications hub adds, about a specification or about code, which an agent applies when it writes and checks when it reads, as no tool does: a ProductSpecRule, a ProjectSpecRule, or a CodeRule, each in a rule set ([AgentRule](metamodel/AgentRule.md)); not a rule of the format, and not a business rule of a product.

### Deliverable

What is delivered and runs, or is installed, as a container of C4 is, e.g. a server app, a web app, or a library released on its own: a product runs on deliverables, and a deliverable is built from projects and names no product, so several products can run on one ([Deliverable](metamodel/Deliverable.md)). A file of the hub, not a specification.

### Root of a hub

The folder with `.specshub/`, `.uspecs/` before 0.24, where people and agents work on products and on the software projects that implement them: the specifications of the hub; the code repositories of `.specshub/repos.yml`, mounted in it; and the code of its own, if any; a repository may hold several hubs, each named once.

### MetaModel

The types of SpecsHub, `metamodel/` of the skill: each element a file with its fields and its rules, the rules across the elements in `rules/`, and every item of a specification an instance of one of its elements; not the [Model](metamodel/Model.md) of a product, which holds the model elements that its contexts share ([the MetaModel](metamodel/README.md)).

### Checker

`scripts/uspecs.py` of the skill: it checks a specification against the rules that the tool checks, writes what is derived, prints the MetaModel of kinds of item by `uspecs.py metamodel`, lists and finds items, and reserves IDs; by `uspecs.py skill`, it checks the skill itself ([Verify](SKILL.md#verify)).

## Specification items

### Numbered item

An item whose ID is the prefix of its type, any segments, and a number unique in the product specification, e.g. `UC-12`, `BR-4`, `R-POS-1`: a UseCase, a BusinessRule, a ProductRequirement, an AccessRule, a ProductGoal, a ProductNonGoal, a Knowledge item, a Scenario, or a Review, see [Prefixes](metamodel/TraceableItem.md#prefixes). A new one takes its number from `uspecs.py reserve` of the checker, see [Reserve IDs](SKILL.md#reserve-ids). An Origin and a DesignItem are named, not numbered; a part of a use case, a UCRequirement, a grant, and a rule of an element are numbered within their item, e.g. `UC-12-R1`, `AR-1-1`, `Order-BR-2`, and take no reserved number.

### Series

The numbered items whose IDs differ only in their number, named by the rest of the ID: `UC` for UC-1, UC-2, and on, and `R-POS` for R-POS-1 and on, apart from `R` for R-37. A product specification has a counter per series, keyed by the name of its hub and its ID, e.g. `shop/ordering/UC`, from which `uspecs.py reserve` takes the next numbers.

A ProductRequirement on the architecture takes the series `R-ARCH`, and one on the UI and UX `R-UX`, in the groups Architecture and UI and UX of `normative/_index.md`, unless the person asks for others, though its source has an ID of its own, e.g. R-QR-9 of a PRD, which stays in the `part` of its upstream, see [Requirement-BR-2](metamodel/Requirement.md#requirement-br-2-its-reference-to-the-source): the series of a PRD names a requirement by the part of the PRD that lists it, which would misname one that holds across the product. It is a convention, which the checker does not read.

### Link

A typed relation between two [TraceableItems](metamodel/TraceableItem.md), such as "derives", "refined by", "applies at", or "verified by". It is written once, as an Upstream of its downstream item; only "references" is written as the use case of a ReferenceStep. Its type is not written: it is the label of the arrow that joins the types of the two items in [Tracing](metamodel/TraceableItem.md#traceableitem-br-2-links-follow-tracing). Naming a LanguageItem, such as the primary actor or a channel, is not a link.

### Upstream, downstream

The two ends of a link: upstream is the source, downstream what follows from it. A link reads, and is drawn, from upstream to downstream.

### Verification

Evaluating the product to determine whether it satisfies the specification on which it was based: "Are we building the product right?" (after Wiegers).

### Implemented

A [Scenario](metamodel/Scenario.md) is implemented when the code it needs is written and its checks pass, and whoever wrote it flags it `@implemented` ([Scenario-BR-8](metamodel/Scenario.md#scenario-br-8-who-flags-it)). A use case is when each of its paths has a Scenario and all of its Scenarios are, and a goal when its use cases are, see `progress` of [UseCase](metamodel/UseCase.md) and [ProductGoal](metamodel/ProductGoal.md).

### Verified

An item is verified when every [VerificationCase](metamodel/VerificationCase.md) directly downstream of it passes: a Scenario flagged `@verified`, by quality assurance, who saw it hold on the real product, or a Review whose verdict is `pass`. The link "verified by" says which VerificationCases are to verify an item, not that they passed. Which items need one: [BR-5](rules/BR-5.md), [BR-6](rules/BR-6.md).

## Semantic problems

### Semantic problem

A fault in what a specification means, not in its form: whoever builds from it would have to choose a meaning on their own, or would build what nobody decided.

SpecsHub handles four kinds, told apart by the statements at fault: two, a [contradiction](#contradiction); one, an [ambiguity](#ambiguity) or a [vagueness](#vagueness); none, a [gap](#gap). Each has its evidence, and what has no evidence is none of them. One that the sources do not settle is an open question that starts with its kind, `// TODO([JaneDoe]): gap: …` ([BR-32](rules/BR-32.md)).

SpecsHub does not handle two more, which take checking of facts, outside the specification: an [uncertainty](#uncertainty), and a [contradiction with a source](#contradiction-with-a-source) that the item does not state. They are semantic problems all the same: no check and no review looks for them, as neither reads the sources, no `// TODO` has them as its kind, and a specification that passes its check may hold them. Whoever writes a Normative item from a source states what it departs from ([Upstream-BR-4](metamodel/Upstream.md#upstream-br-4-a-contradiction-with-a-source-is-stated)), which is what keeps the second one out.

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
