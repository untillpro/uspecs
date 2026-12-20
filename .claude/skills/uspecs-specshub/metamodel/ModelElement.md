# ModelElement

A term of the language of a context, or of the [Model](Model.md) of the product: what use cases act on. Its definition, in a sentence or two, is its description. It is abstract: it is one of six types, written in its `type`, which decides its fields; take the first that fits:

1. [Lookup](Lookup.md): it is a table of values that the product fixes, and changes only with a new version, each row selected by the values of its key fields, e.g. a price list
2. [EntityGroup](EntityGroup.md): it names Entities of its context that use cases manage together, or entity grants cover together, e.g. the articles and the courses of a menu
3. [Entity](Entity.md): it has identity: people tell one from another, whether or not it changes, e.g. a feedback that is never edited, a receipt, or a log entry
4. [Enum](Enum.md): it is exactly one of a fixed list of named values
5. [SimpleType](SimpleType.md): it is a single value with a format or a range, and has no parts
6. [ValueObject](ValueObject.md): it has two or more fields that together are one value; two are equal when all their fields are equal

- extends: [LanguageItem](LanguageItem.md)

## Fields

| Field                  | Written | Meaning                                                                                                                                             |
| ---------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `type`                 | bullet  | `Lookup`, `EntityGroup`, `Entity`, `Enum`, `SimpleType`, or `ValueObject`: which of the six it is, and so which fields it has, see [BR-24](../rules/BR-24.md) |
| `rules: BusinessRule*` | section | Its own rules, each about it alone, under `## Rules`, see [BusinessRule-BR-1](BusinessRule.md#businessrule-br-1-a-rule-about-one-element-alone-is-in-its-file-any-other-at-product-level) |

## Rules

### ModelElement-BR-1: A value or a state is not linked

A value or a state is not an item: it is written in backticks and never linked, e.g. `EatIn`.

- checked_by: agent
- violation: "the order is [`Ready`]"
- fix: "the order is `Ready`"

### ModelElement-BR-2: No rule in the model but its own

A ModelElement states no requirement, and no business rule but its own rules, each about it alone, under `## Rules` ([BusinessRule-BR-1](BusinessRule.md#businessrule-br-1-a-rule-about-one-element-alone-is-in-its-file-any-other-at-product-level)); the requirements, and the rules that name other elements or say who does what or when, name it from where they are.

- checked_by: agent
- violation: a field `outstanding` of `Bill` with "must never be negative"
- fix: `Bill-BR-1: Never negative` under `## Rules` of `Bill`, and the field without the rule

### ModelElement-BR-3: No technical design

A ModelElement has no storage type, key, internal identifier, or timestamp; they belong in the technical design.

- checked_by: agent
- violation: `- fields:` with `id: uuid` and `created_at: timestamp`
- fix: remove them; keep the fields that carry a product decision
