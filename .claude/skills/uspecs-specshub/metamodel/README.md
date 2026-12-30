# MetaModel

The MetaModel of specshub: the types of the items of a specification, from the [ProductSpecification](ProductSpecification.md) down, and how they trace, in [Tracing](TraceableItem.md#tracing). Each element has a file of its own in this folder, with its fields and its rules; the rules across elements are in [rules](../rules/README.md), and how the items are written in files in [format.md](../format.md); the words that are no element, such as a series, in the [glossary](../glossary.md).

Every element of the MetaModel is a type, and every item of a specification is an instance of one: UC-3 is a UseCase, `POS` an ExternalSystem, and its file says it in `- type:` when its ID does not ([BR-24](../rules/BR-24.md)). A [ModelElement](ModelElement.md) is in turn a type, which extends one of six elements, [Lookup](Lookup.md), [EntityGroup](EntityGroup.md), [Entity](Entity.md), [ValueObject](ValueObject.md), [SimpleType](SimpleType.md), or [Enum](Enum.md): `Money` is a ValueObject, and the type of fields, as `price: Money`.

## Elements

- Traceable: [SpecificationItem](SpecificationItem.md), [TraceableItem](TraceableItem.md), [Upstream](Upstream.md), [Origin](Origin.md), [Stakeholder](Stakeholder.md), [TargetGroup](TargetGroup.md), [ExternalSpec](ExternalSpec.md), [Goal](Goal.md), [ProductGoal](ProductGoal.md), [ProductNonGoal](ProductNonGoal.md), [BusinessRule](BusinessRule.md), [Requirement](Requirement.md), [ProductRequirement](ProductRequirement.md), [UCRequirement](UCRequirement.md), [AccessRule](AccessRule.md), [EntityGrant](EntityGrant.md), [ChannelGrant](ChannelGrant.md), [Knowledge](Knowledge.md), [UseCase](UseCase.md), [Path](Path.md), [Step](Step.md), [ActionStep](ActionStep.md), [ReferenceStep](ReferenceStep.md), [Outcome](Outcome.md), [VerificationCase](VerificationCase.md), [Scenario](Scenario.md)
- Language: [LanguageItem](LanguageItem.md), [Actor](Actor.md), [Role](Role.md), [RoleGroup](RoleGroup.md), [ExternalSystem](ExternalSystem.md), [System](System.md), [Channel](Channel.md), [Variation](Variation.md), [Context](Context.md), [ModelElement](ModelElement.md), [Lookup](Lookup.md), [EntityGroup](EntityGroup.md), [Entity](Entity.md), [ValueObject](ValueObject.md), [Enum](Enum.md), [SimpleType](SimpleType.md), [Attribute](Attribute.md), [Transition](Transition.md)
- Design: [ProductDesign](ProductDesign.md), [DesignItem](DesignItem.md), [ChannelDesign](ChannelDesign.md), [UIChannelDesign](UIChannelDesign.md), [InteractionContext](InteractionContext.md), [UIInteractionContext](UIInteractionContext.md), [HTMLInteractionContext](HTMLInteractionContext.md), [Part](Part.md), [InteractionDesignSystem](InteractionDesignSystem.md), [UIDesignSystem](UIDesignSystem.md), [HTMLDesignSystem](HTMLDesignSystem.md), [Token](Token.md), [InteractionDesignComponent](InteractionDesignComponent.md), [UIComponent](UIComponent.md), [HTMLComponent](HTMLComponent.md)
- Specifications: [Specification](Specification.md), [SpecificationsHub](SpecificationsHub.md), [ProductSpecification](ProductSpecification.md), [ProductDeliverables](ProductDeliverables.md), [Deliverable](Deliverable.md), [ProjectSpecification](ProjectSpecification.md), [Architecture](Architecture.md), [Subsystem](Subsystem.md), [SubsystemComponent](SubsystemComponent.md), [Issue](Issue.md), [LibrarySpecification](LibrarySpecification.md), [RuleSet](RuleSet.md), [AgentRule](AgentRule.md), [ProductSpecRule](ProductSpecRule.md), [ProjectSpecRule](ProjectSpecRule.md), [CodeRule](CodeRule.md)
- Other: [Grouped](Grouped.md), [Group](Group.md), [Model](Model.md), [Normative](Normative.md), [Feature](Feature.md), [Glossary](Glossary.md), [Term](Term.md), [Enum types](EnumTypes.md), [Built-in types](BuiltInTypes.md)

## Fields

The file of an element has its description, `- extends:` with the element it extends, `## Fields`, and `## Rules`. An element whose description says "It is abstract" has no instance of its own, e.g. [DesignItem](DesignItem.md): every instance is of a concrete element that extends it, and `uspecs.py` reads the words so.

## Typed by class

Where neither the path of a file nor the prefix of an ID tells the class of what it holds, the file says it in `- type:`, after its description, the name of a concrete element of the MetaModel that extends the base its place has, and no list of values is kept apart: the types are the elements of the MetaModel themselves ([BR-24](../rules/BR-24.md)). `uspecs.py` finds the element by its name, checks that it is concrete and extends that base, and checks the file by its fields and its rules; a new class is a new file of the MetaModel, and no change of a list. A class may say in the MetaModel what holds for each of its instances, a field written `class`, e.g. `supports` of an [HTMLDesignSystem](HTMLDesignSystem.md), the class of the interaction contexts of the channels that draw with it, which no file writes and `uspecs.py` reads through the instances, e.g. from an interaction context to its channel, to the design system that the channel names, and to its class. A table of fields lists only the fields that an element adds, or that it changes from the element it extends.

- A field is named in snake_case. A collection, a reference to another item, or a field of an [enum type](EnumTypes.md) is written `name: Type`, with a mark on the type of a collection: `+` one or more, `*` zero or more; `A | B` takes either. A field without a type is text
- "(optional)" may be left out; a field whose type is a collection marked `*` may be left out too. "(derived)" is computed from other fields and never written by hand
- A reference that names no item has the value `none`
- The column Written says where a field is written in a file, see [format.md](../format.md): `title`, `description`, `bullet` for `- field: value`, `section` for a heading of the file, or of the README.md of a folder, `folder` for a collection that is a folder of its own, e.g. `normative/` of the ProductSpecification, `files` for items that are files of the folder of their container, named by their IDs, `rows` for the rows of a table of a README.md, `body` for what a file holds below its first line, `heading` for the heading of a path, or of a group, `list` for the numbered steps of a path, `step` for the text of a step, `tags` for the tags of a Scenario, `link` and `sub-bullet` for an upstream, `sub-bullet` for the outcomes of a step, `yaml` for a key of a YAML file of `.specshub/` of a hub, `class` for what the element says for each of its instances, written in no file, see [Typed by class](#typed-by-class), `never` for a field that the element does not have, and `-` for a derived field

An element has the fields of the elements it extends. A field declared again in an element that extends another narrows the type of the inherited one, as `{redefines}` does in UML: its values are some of those of the field it narrows, never others, e.g. the `id` of a [SpecificationItem](SpecificationItem.md), any ID, narrowed by [AgentRule](AgentRule.md) to `<PREFIX>-<n>`, and by [CodeRule](CodeRule.md) to `CR-<n>`; it may say where it is written for that element, e.g. the `id` of a [Scenario](Scenario.md), in its tags; and `never` narrows a collection marked `*` to none, e.g. the `upstreams` of an [Origin](Origin.md).

`uspecs.py` reads these tables and the [enum types](EnumTypes.md): the fields of an item of a type are the fields written `bullet` in the file of its element and in those it extends, required unless "(optional)" or `*`; a derived field is never written. A change to a table changes what `uspecs.py` checks.

## Rules

A rule is an invariant that a specification satisfies. Its ID is `<Element>-BR-n` for a rule of one element, in the file of that element, and `BR-n` for a rule across elements, in [rules](../rules/README.md); in the output of `uspecs.py` and in the reports of the agent, it is written with the prefix of the skill, e.g. `uspecs-specshub/ActionStep-BR-1`, so that it is never taken for a BusinessRule of a specification, such as `BR-3`, or `Money-BR-1` of an element.

The title of a rule states it, in a sentence that an author can write by: "An ID has the form of its type", never a topic, such as "The form of an ID". `uspecs.py metamodel` prints a rule that the tool checks as its ID and its title alone, and a rule that the agent checks, in full or in part, with its words; `uspecs.py metamodel <rule ID>...` prints rules in full, to explain them.

Each rule has its invariant, then:

- `checked_by`: `tool` when `uspecs.py` checks it, `tool, partly` when it checks a part, and `agent` when only reading can check it
- `violation`: an example of a violation
- `fix`: how to fix it

A rule over items and links that `uspecs.py` checks is written in Datalog, in a `datalog` block of the rule, which states it: no sentence repeats what the block says, and words stay only for what Datalog cannot say, or why the rule is so. The block derives `error(<rule ID>, X)` for each item X that fails the rule, and `why(<rule ID>, X, <text>, Y)` for why, Y in place of `{}` in the text; it reads the facts that the checker gives, defined in [Facts](TraceableItem.md#facts), and the predicates that other blocks derive, such as `linked`. A block may hold fixed facts too, e.g. the order of [ItemStatus](EnumTypes.md#the-order-of-itemstatus). The checker reads every `datalog` block of the MetaModel and of [rules](../rules/README.md) as one program, refuses a rule whose variable is only under `not`, or a negation through a cycle, and reports each error at its item, e.g.:

```datalog
error("TraceableItem-BR-3", X) :- linked(X, X).
```

There are no guidelines: what a specification must be is a rule, and advice on how to work is in the procedures of [SKILL.md](../SKILL.md).

Every check of `uspecs.py` names the rule it checks; `uspecs.py skill` reports a rule with `checked_by: tool` that no check names, and a check that names no rule, see [SKILL.md](../SKILL.md#verify).
