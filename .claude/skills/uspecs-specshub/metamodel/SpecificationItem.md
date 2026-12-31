# SpecificationItem

An item of the product specification. It is abstract: every SpecificationItem is a [TraceableItem](TraceableItem.md) or a [LanguageItem](LanguageItem.md). The items are listed in [the MetaModel](README.md).

## Fields

| Field                    | Written     | Meaning                                                                                                                                                                                                                |
| ------------------------ | ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `id`                     | title       | For a TraceableItem, unique in the product specification, see [Prefixes](TraceableItem.md#prefixes). For a LanguageItem or a [DesignItem](DesignItem.md), a short name, unique among the items of its container, e.g. `payments`, `KioskGuest`, `Kiosk`, `Order`. Narrowed by [AgentRule](AgentRule.md), `<PREFIX>-<n>`, and by [Scenario](Scenario.md), its tag |
| `qualified_id` (derived) | -           | Its ID, when that is unique in the product specification or the item is at product level, e.g. `UC-12`, `Guest`; otherwise the qualified ID of its container, `/`, and its ID, e.g. `payments/Bill`; a DesignItem always the qualified ID of its container, its channel or `ds`, `/`, and its ID, e.g. `TableQR/Bill`, `ds/BillLines` |
| `spec_path` (derived)    | -           | The path of its file, from the folder of its specification, e.g. `contexts/payments/uc/UC-12.md`, see [Spec path](../glossary.md#spec-path) |
| `name` (optional)        | title       | A readable title, e.g. "Process refund"                                                                                                                                                                                |
| `description` (optional) | description | What it is, in a sentence or two                                                                                                                                                                                       |
| `status: ItemStatus`     | bullet      | Whether it is agreed: `proposed` until it is decided, then `approved`, `deferred`, or `rejected`; an item is written with the status it has, `approved` too when it is agreed already, as an item that a source states is, see [Sources](../guides/sources.md). A deferred item waits for a later version: it stays in the specification, and goes back to `proposed` when it is taken up. A rejected item stays as a record of what was turned down |

## Rules

### SpecificationItem-BR-1: An ID has the form of its type

An ID has the form of its type, and contains no `/`:

- A TraceableItem: the prefix of its type, then one or more segments, all joined by `-` in uppercase kebab-case, see [Prefixes](TraceableItem.md#prefixes); a UCRequirement: the ID of its use case, `-R`, and a number, e.g. `UC-12-R1`
- A Stakeholder and a TargetGroup: its name, in PascalCase, e.g. `ProductManagement`, `OnlineShoppers`; an ExternalSpec: a short name in uppercase kebab-case, e.g. `EU-FIC`
- A LanguageItem: PascalCase, e.g. `KioskGuest`, `Kiosk`, `Bill`; but a Context in lowercase kebab-case, since it also names a folder, e.g. `payments`
- A DesignItem: PascalCase, as a LanguageItem, e.g. `Order`, `ArticleButton`

- checked_by: tool
- violation: `# BR_3: One payment per bill`, `# kioskGuest: Kiosk guest`, a context folder `Payments/`
- fix: `# BR-3: One payment per bill`, `# KioskGuest: Kiosk guest`, `payments/`

### SpecificationItem-BR-2: Its qualified ID is unique

A qualified ID is unique in the product specification.

- checked_by: tool
- violation: `UC-12.md` in `contexts/payments/uc/` and another `UC-12.md` in `journeys/`
- fix: give one of them a new ID; a numbered item takes a reserved number, as [Reserve IDs](../SKILL.md#reserve-ids) says

### SpecificationItem-BR-3: It is referred to by its ID, never by its name

An item is referred to by its qualified ID, never by its name.

- checked_by: agent
- violation: "as the rule One payment per bill says"
- fix: "as [BR-3] says"

### SpecificationItem-BR-4: The title of an item is its ID and its name

The `#` title of the file of an item, or the heading of an item inside a file, is its ID, `: `, and its name; or its ID alone, when it has no name or its name only repeats its ID.

- checked_by: tool
- violation: `# BR-3 One payment per bill`
- fix: `# BR-3: One payment per bill`

### SpecificationItem-BR-5: The description comes first

The description is the first paragraph, right after the heading and before the fields.

- checked_by: tool
- violation: the fields, then the paragraph "A bill is paid only once."
- fix: the paragraph right after the title, then the fields

### SpecificationItem-BR-6: A statement has a name and a description

A ProductGoal, a ProductNonGoal, a BusinessRule, a Requirement, or a Knowledge item is a statement: its name is a short title that a table can show, and its description is the statement; both are required.

- checked_by: tool
- violation: `# BR-16` with the statement in its title
- fix: `# BR-16: Google review for every guest`, then "Every guest is invited to a Google review, whatever their rating."

### SpecificationItem-BR-7: A field is one bullet

A field is one bullet after the description, `- field: value`, written once, with a value; an optional field without a value is left out.

- checked_by: tool
- violation: `- status approved`; `- status:` with nothing after it; two `- status:` bullets
- fix: one `- status: approved`

### SpecificationItem-BR-8: It has only the fields of its type, and every required one

An item has only the fields of its type, e.g. a ModelElement with `- type: Entity` those of Entity, every required field of its type, and no derived field.

- checked_by: tool
- violation: a use case with `- home_context: payments`, or without `- primary_actor:`
- fix: remove `home_context`, which is derived; add `primary_actor`

### SpecificationItem-BR-9: The value of a field is of the type of the field

A field of an enum type takes one of the values of that type; a reference is one link to an item of the type of the field, and a collection of references is links separated by commas.

- checked_by: tool
- violation: `- status: done`; `- primary_actor: Guest`; `- primary_actor: [`POS`]`
- fix: `- status: approved`; `- primary_actor: [`Guest`]`, a link to a Role

### SpecificationItem-BR-10: One statement per item

An item states one thing; a second thing is a second item.

- checked_by: agent
- violation: "A bill is paid only once, and the tips go to the staff."
- fix: two BusinessRules, one per statement

### SpecificationItem-BR-11: The status is written

Every item states its status; there is no default. Only the paths and steps of a use case have none of their own: theirs is that of their use case. A Scenario writes it as a tag, e.g. `@proposed`.

- checked_by: tool
- violation: a BusinessRule, a Role, or a ModelElement without `- status:`
- fix: `- status: proposed`

### SpecificationItem-BR-12: An approved item has no open question

An approved item has no [open question](../glossary.md#open-question); an approved use case has none in its paths either. A decision does not count.

So nothing is built from an item with an open question, whatever its [severity](../glossary.md#severity), as it would be built on a guess: only an approved Scenario is flagged, and what it verifies is approved too ([Scenario-BR-7](Scenario.md#scenario-br-7-it-has-one-flag-at-most-and-only-while-it-is-approved), [SpecificationItem-BR-13](#specificationitem-br-13-it-references-no-item-less-decided-than-itself)). `uspecs.py approve` approves no item with one.

A problem found in an approved item is settled at once: by the code, when the item is implemented, or by another source, a decision of an agent that names it ([BR-3](../rules/BR-3.md)); by a person; or else the item goes back to `proposed`, with its question, and so does each approved item that rests on it, all without their progress and their flags, which only an approved item has.

- checked_by: tool
- violation: `- status: approved`, given to an item that has the open question `Q-7`
- fix: Q-7 answered, by a person or from the sources, or the item `proposed` until it is

### SpecificationItem-BR-13: It references no item less decided than itself

```datalog
% An approved item may rest on a proposed Knowledge item, an assumption made knowingly
assumed(H, T) :- references(H, T), status(H, "approved"), status(T, "proposed"), type(T, "Knowledge").
less_decided_reference(H, T) :- references(H, T), status(H, SH), status(T, ST), more_decided(SH, ST), not assumed(H, T).
error("SpecificationItem-BR-13", H) :- less_decided_reference(H, T).
why("SpecificationItem-BR-13", H, "it references {}, which is less decided", T) :- less_decided_reference(H, T).
```

The order of the statuses is in [Enum types](EnumTypes.md#the-order-of-itemstatus); a reference is an upstream, the use case of a ReferenceStep, or a link to a LanguageItem, and a path and a step reference as their use case does.

So nothing but a rejected item follows from a rejected one, and what rests on a deferred item, a VerificationCase too, is deferred with it, or rejected: a deferred rule that would apply at a proposed use case is linked once it is taken up.

- checked_by: tool
- violation: an approved use case whose step names a proposed Role; a proposed requirement with a deferred BusinessRule as its upstream; a proposed Scenario of a deferred requirement
- fix: approve the Role first; defer the requirement, or remove the upstream; defer the Scenario with its requirement

### SpecificationItem-BR-14: An item that holds only under a setting says so in `applies_when`

A requirement, a business rule, a use case, or an extension that holds only while a setting has a value says so in its `applies_when`, after `status` and `applies_in`: a condition on a field of a linked Entity or ValueObject, in the form of [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked), e.g. ``- applies_when: [`QRCode`].tips is `true` ``, or a sub-bullet each for several, which all hold; two alternatives are two items. A setting is what an owner, a tenant, or a user chooses, such as a flag or the features of a plan; where the product runs, such as a market, is a variant, see [Variation](Variation.md), and an item may have both, both holding. The element of a condition is the one the behaviour runs in, e.g. the QR code that the guest scanned. Its description does not repeat the condition. A ModelElement has no `applies_when`: a part of it that exists only under a setting says so in words, as it is data, not behaviour.

The tool checks the form of each condition, its field, and its values; where the item is cited, it notes a use case, an extension, or a step with no `applies_when` of its own or of its use case, for the author to confirm that it runs only then.

- checked_by: tool, partly
- violation: a use case with the precondition "Payments are enabled for the QR code of the table"; ``- applies_when: [`QRCode`].tips is `yes` ``; ``- applies_when: [`QRCode`].features has `Payment` and [`QRCode`].tips is `true` ``
- fix: ``- applies_when: [`QRCode`].features has `Payment` ``, and a precondition of what must already be true; `` `true` ``; a sub-bullet each, ``- [`QRCode`].features has `Payment` `` and ``- [`QRCode`].tips is `true` ``

### SpecificationItem-BR-15: A condition in a description is checked as in a step

A condition written in the form of [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked) in the description of an item is checked as in a step: its field a field of its element, its operator one for that field, and its values ones that the field holds. A condition said in words is not checked, so a condition that matters is written in the form, or in a field of its own, such as `applies_when`.

- checked_by: tool
- violation: in the description of a rule, ``[`QRCode`].feature has `Payment` ``, a field that `QRCode` does not have; ``[`QRCode`].features is `Payment` ``, `is` on a field of several values
- fix: ``[`QRCode`].features has `Payment` ``
