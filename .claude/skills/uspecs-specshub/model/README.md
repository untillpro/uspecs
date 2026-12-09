# Model

The model of specshub: the types of the items of a specification, from the [Product](Product.md) down, and how they trace, in [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing). Each element has a file of its own in this folder, with its fields and its rules; the rules across elements are in [rules](../rules/README.md), and how the items are written in files in [format.md](../format.md).

Every element of the model is a type, and every item of a specification is an instance of one: UC-3 is a UseCase, `POS` an ExternalSystem, and its file says it in `- type:` when its ID does not ([BR-24](../rules/BR-24.md)). A [ModelElement](ModelElement.md) is in turn a type, which extends one of six elements, [Lookup](Lookup.md), [EntityGroup](EntityGroup.md), [Entity](Entity.md), [ValueObject](ValueObject.md), [SimpleType](SimpleType.md), or [Enum](Enum.md): `Money` is a ValueObject, and the type of fields, as `price: Money`.

## Elements

- Traceable: [SpecificationItem](SpecificationItem.md), [TraceableItem](TraceableItem.md), [Upstream](Upstream.md), [Origin](Origin.md), [Stakeholder](Stakeholder.md), [ExternalSpec](ExternalSpec.md), [Goal](Goal.md), [ProductGoal](ProductGoal.md), [ProductNonGoal](ProductNonGoal.md), [BusinessRule](BusinessRule.md), [Requirement](Requirement.md), [ProductRequirement](ProductRequirement.md), [UCRequirement](UCRequirement.md), [AccessRule](AccessRule.md), [EntityGrant](EntityGrant.md), [ChannelGrant](ChannelGrant.md), [Knowledge](Knowledge.md), [UseCase](UseCase.md), [Path](Path.md), [Step](Step.md), [ActionStep](ActionStep.md), [ReferenceStep](ReferenceStep.md), [Outcome](Outcome.md), [VerificationCase](VerificationCase.md), [Scenario](Scenario.md), [Review](Review.md)
- Language: [LanguageItem](LanguageItem.md), [Actor](Actor.md), [Role](Role.md), [RoleGroup](RoleGroup.md), [ExternalSystem](ExternalSystem.md), [System](System.md), [Channel](Channel.md), [Variation](Variation.md), [Context](Context.md), [ModelElement](ModelElement.md), [Lookup](Lookup.md), [EntityGroup](EntityGroup.md), [Entity](Entity.md), [ValueObject](ValueObject.md), [Enum](Enum.md), [SimpleType](SimpleType.md), [Attribute](Attribute.md), [Transition](Transition.md)
- Design: [Design](Design.md), [DesignItem](DesignItem.md), [ChannelDesign](ChannelDesign.md), [UIDesign](UIDesign.md), [Shell](Shell.md), [InteractionContext](InteractionContext.md), [Part](Part.md), [DesignSystem](DesignSystem.md), [Token](Token.md), [Component](Component.md)
- Other: [Product](Product.md), [Grouped](Grouped.md), [Group](Group.md), [Model](Model.md), [Normative](Normative.md), [Feature](Feature.md), [Glossary](Glossary.md), [Term](Term.md), [Enum types](EnumTypes.md), [Built-in types](BuiltInTypes.md)

## Fields

The file of an element has its description, `- extends:` with the element it extends, `## Fields`, and `## Rules`. A table of fields lists only the fields that an element adds, or that it changes from the element it extends.

- A field is named in snake_case. A collection, a reference to another item, or a field of an [enum type](EnumTypes.md) is written `name: Type`, with a mark on the type of a collection: `+` one or more, `*` zero or more; `A | B` takes either. A field without a type is text
- "(optional)" may be left out; a field whose type is a collection marked `*` may be left out too. "(derived)" is computed from other fields and never written by hand
- A reference that names no item has the value `none`
- The column Written says where a field is written in a file, see [format.md](../format.md): `title`, `description`, `bullet` for `- field: value`, `section` for a heading of the file, or of the README.md of a folder, `folder` for a collection that is a folder of its own, e.g. `normative/` of the Product, `files` for items that are files of the folder of their container, named by their IDs, `rows` for the rows of a table of a README.md, `body` for what a file holds below its first line, `heading` for the heading of a path, or of a group, `list` for the numbered steps of a path, `step` for the text of a step, `tags` for the tags of a Scenario, `link` and `sub-bullet` for an upstream, `sub-bullet` for the outcomes of a step, `never` for a field that the element does not have, and `-` for a derived field

`check.py` reads these tables and the [enum types](EnumTypes.md): the fields of an item of a type are the fields written `bullet` in the file of its element and in those it extends, required unless "(optional)" or `*`; a derived field is never written. A change to a table changes what `check.py` checks.

## Rules

A rule is an invariant that a specification satisfies. Its ID is `<Element>-BR-n` for a rule of one element, in the file of that element, and `BR-n` for a rule across elements, in [rules](../rules/README.md); in the output of `check.py` and in the reports of the agent, it is written with the prefix of the skill, e.g. `uspecs-specshub/ActionStep-BR-1`, so that it is never taken for a BusinessRule of a specification, such as `BR-3`, or `Money-BR-1` of an element.

Each rule has its invariant, then:

- `checked_by`: `tool` when `check.py` checks it, `tool, partly` when it checks a part, and `agent` when only reading can check it
- `violation`: an example of a violation
- `fix`: how to fix it

There are no guidelines: what a specification must be is a rule, and advice on how to work is in the procedures of [SKILL.md](../SKILL.md).

Every check of `check.py` names the rule it checks; `check.py --skill` reports a rule with `checked_by: tool` that no check names, and a check that names no rule, see [SKILL.md](../SKILL.md#verify).

## Glossary

### Journey

A use case whose steps reach more than one context; it is listed under `journeys`.

### Link

A typed relation between two [TraceableItems](TraceableItem.md), such as "derives", "refined by", "applies at", or "verified by". It is written once, as an Upstream of its downstream item; only "references" is written as the use case of a ReferenceStep. Its type is not written: it is the label of the arrow that joins the types of the two items in [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing). Naming a LanguageItem, such as the primary actor or a channel, is not a link.

### Upstream, downstream

The two ends of a link: upstream is the source, downstream what follows from it. A link reads, and is drawn, from upstream to downstream.

### Numbered item

An item whose ID is the prefix of its type, any segments, and a number unique in the product specification, e.g. `UC-12`, `BR-4`, `R-POS-1`: a UseCase, a BusinessRule, a ProductRequirement, an AccessRule, a ProductGoal, a ProductNonGoal, a Knowledge item, a Scenario, or a Review, see [Prefixes](TraceableItem.md#prefixes). A new one takes its number from `--reserve` of the checker, see [Reserve IDs](../SKILL.md#reserve-ids). An Origin and a DesignItem are named, not numbered; a part of a use case, a UCRequirement, a grant, and a rule of an element are numbered within their item, e.g. `UC-12-R1`, `AR-1-1`, `Order-BR-2`, and take no reserved number.

### Series

The numbered items whose IDs differ only in their number, named by the rest of the ID: `UC` for UC-1, UC-2, and on, and `R-POS` for R-POS-1 and on, apart from `R` for R-37. A product specification has a counter per series, from which `--reserve` takes the next numbers.

A ProductRequirement on the architecture takes the series `R-ARCH`, and one on the UI and UX `R-UX`, in the groups Architecture and UI and UX of `normative/README.md`, unless the person asks for others, though its source has an ID of its own, e.g. R-QR-9 of a PRD, which stays in the `part` of its upstream, see [Requirement-BR-2](Requirement.md#requirement-br-2-its-reference-to-the-source): the series of a PRD names a requirement by the part of the PRD that lists it, which would misname one that holds across the product. It is a convention, which the checker does not read.

### Derived

A field computed from other fields and never written by hand. It is marked "(derived)" in the tables.

### Verification

Evaluating the product to determine whether it satisfies the specification on which it was based: "Are we building the product right?" (after Wiegers).

### Verified

An item is verified when the latest result of every [VerificationCase](VerificationCase.md) directly downstream of it is a pass. The link "verified by" says which VerificationCases are to verify an item, not that they passed. Which items need one: [BR-5](../rules/BR-5.md), [BR-6](../rules/BR-6.md).

### Request

A step of a Role, a RoleGroup, or an ExternalSystem, which asks the System for something. The entity grants are checked against requests, see [EntityGrant](EntityGrant.md).

### Answer

The step of the System right after a request. Its outcomes, with those of the request itself, give the operation of the request.

### Operation

What a request does with its Entities: `see` when neither it nor its answer writes anything, `change` for an outcome with no word, `create` for an outcome `new`, and `delete` for an outcome `deleted`, see [Outcome](Outcome.md).

### Scope

What a grant covers: `all`, contexts, entity groups, Entities, or fields of an Entity; `except` leaves parts of `all` or of contexts out.

### Default grant

A grant over `all` or over whole contexts. It holds at every request of its actors in its scope, and no step cites it.

### Narrow grant

A grant over entity groups, Entities, or fields. It is cited at the requests it enables, so that a reader of the use case sees its condition.

### Restricted Role

A Role that an entity grant names, directly, through a RoleGroup, or as a Role that it specializes. It may make only the requests that its entity grants cover; a Role that no entity grant names is unrestricted within its use cases.
