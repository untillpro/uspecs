# Format: Model and variations

The model of a context or of the product, its elements a file each, the variations where the product runs, and the settings that its owners choose. See the [format](../format.md) for the other parts.

## Model elements

The ModelElements of a context, or of the product, are its model: a file each in its `model/` folder, named by the ID of the element, with its definition as its description, then its type, its fields, its body, and its own rules. The `_index.md` of `model/` indexes them, with their type and definition. Three files of `contexts/payments/model/`:

```markdown
# Bill

The POS view of the open tab of a table, with its paid and outstanding amounts.

- status: approved
- type: Entity
- identity: its table; one bill per [`OpenTab`]
- fields:
  - lines+: [`BillLine`]
  - outstanding: decimal, 2 decimal places, read live from the POS
  - status: [`BillStatus`]
- transitions of status:
  - Open -> Paid: the outstanding amount reaches zero

## Rules

### Bill-BR-1: Never negative

The outstanding amount of a bill is never below zero.

- upstreams: [ProductManagement]
- status: approved
```

```markdown
# BillLine

One ordered article on a [`Bill`], with how many of its pieces are paid.

- status: approved
- type: Entity
- identity: its line on the bill
- owner: [`Bill`]
- fields:
  - article: string(100), as the POS bill names it
  - quantity: integer, 1 or more
```

```markdown
# BillStatus

Where a bill is in its payment.

- status: approved
- type: Enum
- values: Open, Paid
```

- `fields` and `transitions of <field>` have their entries as sub-bullets ([Attribute-BR-1](../metamodel/Attribute.md#attribute-br-1-it-is-a-sub-bullet-name-type-its-name-once-among-its-fields), [Transition-BR-1](../metamodel/Transition.md#transition-br-1-it-is-a-sub-bullet-from---to-when-its-states-in-pascalcase))
  - A field is `name: type`, with the mark after the name: none for exactly one, `?` one or none, `+` one or more, `*` any number. The type starts with a link to a ModelElement, a link to a [Variation](../metamodel/Variation.md), whose variants are then its values, or a [built-in type](../metamodel/BuiltInTypes.md), such as `string(40)`, `text(500)`, `image(2 MB)`, `integer`, `decimal`, `bool`, `date`, `time`, `datetime`, `duration`, or ``one of `Clean`, `Classic` ``; words may follow, e.g. `quantity: integer, 1 or more` ([Attribute-BR-2](../metamodel/Attribute.md#attribute-br-2-its-type-starts-with-what-it-holds))
  - A field whose type is an inline ValueObject has its inner fields as sub-bullets under it, two or more, and only words after `: `, e.g. `opening_hours+: one per day` with `- day: one of `Monday`, …` and `- open: time` under it; an inner field has none of its own. A ValueObject that two or more elements hold, or that another item names, is a file of its own ([ValueObject](../metamodel/ValueObject.md), [Attribute-BR-1](../metamodel/Attribute.md#attribute-br-1-it-is-a-sub-bullet-name-type-its-name-once-among-its-fields), [Attribute-BR-2](../metamodel/Attribute.md#attribute-br-2-its-type-starts-with-what-it-holds))
  - A transition is `From -> To: when`, with the states in PascalCase
- The lifecycle of an entity is a field of one value whose type is an Enum, named in the words of the business, e.g. `status: [`BillStatus`]`, its values the states, and `transitions of status` under the fields says what moves it; an entity may have two lifecycles, each a field of its own Enum ([Entity-BR-3](../metamodel/Entity.md#entity-br-3-its-lifecycle-is-a-field), [Entity-BR-4](../metamodel/Entity.md#entity-br-4-every-state-is-reached))
- A field that follows from others is `computed by` its rule, a BusinessRule of its element or in `normative/`, in the words after its type, e.g. `total: decimal, 2 decimal places, computed by [Order-BR-1]`; no step writes it, and a step moves a lifecycle that a rule computes only by its transitions, so that it keeps its state where its rule gives none ([Attribute-BR-3](../metamodel/Attribute.md#attribute-br-3-a-field-that-follows-from-others-names-the-rule-that-computes-it))
- `owner` is written in the file of the part, an entity, and names the entity that owns it, the root of an aggregate, which holds it by a field: `- owner: [`Bill`]` in `BillLine`, and `lines+: [`BillLine`]` in `Bill`; the parts are created and removed with their owner ([Entity-BR-1](../metamodel/Entity.md#entity-br-1-its-owner-is-an-entity-of-its-context), [Entity-BR-2](../metamodel/Entity.md#entity-br-2-an-owned-entity-is-held-by-a-field-of-its-owner))
- `values` are PascalCase names separated by commas ([Enum-BR-1](../metamodel/Enum.md#enum-br-1-its-values-are-pascalcase-names-each-once))
- The `format` of a simple type starts with a built-in type, e.g. `format: integer, from 1 to 999, shown with 3 digits`; a value with parts is a value object ([SimpleType-BR-1](../metamodel/SimpleType.md#simpletype-br-1-its-format-starts-with-its-built-in-type))
- A value or a state is written in backticks, e.g. `EatIn` ([ModelElement-BR-1](../metamodel/ModelElement.md#modelelement-br-1-a-value-or-a-state-is-not-linked))
- `## Rules` holds the rules of the element, each a `###` BusinessRule with the ID `<Element>-BR-n`, numbered from 1 in the element, and the fields of a BusinessRule; each says what a valid value or state of the element is, and links no other element than those its fields hold. A rule that names another element, or says who does what or when, is in `normative/` ([BusinessRule-BR-1](../metamodel/BusinessRule.md#businessrule-br-1-a-rule-about-one-element-alone-is-in-its-file-any-other-at-product-level), [BusinessRule-BR-3](../metamodel/BusinessRule.md#businessrule-br-3-a-rule-of-an-element-is-about-it-alone))
- A document that the product prints or sends, such as a receipt, a report, or an email, is the Entity it records, or a ValueObject when it is not kept: its fields are what it shows, in the order it shows them; a part that repeats is an inline ValueObject, or a ValueObject of its own, and a computed field is `computed by` its rule, e.g. `total: decimal, 2 decimal places, computed by [Receipt-BR-1]`. Its layout is a UIUXConstraint, and the language it is in a Requirement
- A Role whose people the product keeps as records, such as staff with a name, a code, and permissions, has an Entity in each context that keeps them, which the Role names, one per context, e.g. `- kept_as: [`staff/Waiter`]` in `VenueStaff`; a field links that Entity, never the Role, e.g. `served_by: [`staff/Waiter`]` ([Role-BR-3](../metamodel/Role.md#role-br-3-its-data-is-held-by-the-entity-it-is-kept-as))
- Entities of one context that use cases manage together, or that grants cover together, are an entity group, `- type: EntityGroup`, with `- members:`, two or more Entities of its context, named by a plural or collective noun, e.g. `# MenuItems: Menu items` with `- members: [`Article`], [`Course`]` ([EntityGroup-BR-1](../metamodel/EntityGroup.md#entitygroup-br-1-its-members-are-two-or-more-entities-of-its-context), [EntityGroup-BR-2](../metamodel/EntityGroup.md#entitygroup-br-2-its-name-is-a-plural-or-collective-noun-for-its-members))
- A table of values that the product fixes, and changes only with a new version, such as a price list, is a lookup, `- type: Lookup`: its key fields in `- key:`, its fields, then its rows in a table, a column per field, in their order; a key field typed by `one of` or an Enum, with `Other` for the values that no row names; never a rule per row, and never an Entity, whose records people change while the product runs ([Lookup-BR-1](../metamodel/Lookup.md#lookup-br-1-its-columns-are-its-fields) to [Lookup-BR-4](../metamodel/Lookup.md#lookup-br-4-a-row-with-the-key-other-holds-for-every-value-that-no-row-names)), e.g.:

  ```markdown
  # DeliveryFees

  The delivery fee of an order, by its zone and its size.

  - status: approved
  - type: Lookup
  - key: zone, size
  - fields:
    - zone: one of `City`, `Other`
    - size: one of `Small`, `Large`
    - fee: decimal, 2 decimal places

  | zone    | size    | fee  |
  | ------- | ------- | ---- |
  | `City`  | `Small` | 3.00 |
  | `City`  | `Large` | 5.00 |
  | `Other` | `Small` | 6.00 |
  | `Other` | `Large` | 9.00 |
  ```

The model of the product, `model/` at the root, holds the value types that two or more contexts use alike, and whose meaning none of them defines, see [Model](../metamodel/Model.md). Its elements are written as those of a context, and on top: no Entity ([Model-BR-1](../metamodel/Model.md#model-br-1-it-holds-no-entity)), nothing of a context linked ([Model-BR-2](../metamodel/Model.md#model-br-2-it-depends-on-no-context)), each linked by two or more contexts ([Model-BR-3](../metamodel/Model.md#model-br-3-each-of-its-elements-is-linked-by-two-or-more-contexts)), and an ID that no context uses ([Model-BR-4](../metamodel/Model.md#model-br-4-no-context-has-an-element-with-the-id-of-one-of-its-elements)).

- A context links an element of the product as any element, e.g. `` - price: [`Money`] ``
- Every such element starts in `model/` itself, in no group; a group of its index, or a subfolder such as `model/money/`, groups them only when the person asks ([Grouped-BR-2](../metamodel/Grouped.md#grouped-br-2-a-group-or-a-subfolder-is-added-only-when-the-person-asks), [BR-25](../rules/BR-25.md)), and the ID of an element depends neither on its group nor on its subfolder ([BR-26](../rules/BR-26.md))

## Variations

A Variation is a file in `variations/`, named by its ID, e.g. `Market.md`, with its variants as sub-bullets, a region nested under its variant, and its groups. The `_index.md` of `variations/` indexes them, with their variants and groups.

```markdown
# Market

The market of a venue: a country, or a region of one.

- status: approved
- variants:
  - Germany
  - Austria
  - Spain
    - BasqueCountry: the provinces of Araba, Bizkaia, and Gipuzkoa
- groups:
  - Fiscal: Germany, Austria
```

- A variant, or a group, is a PascalCase name, then `: ` and words if any, each name once in the variation; a variant states no behaviour, and a group lists two or more variants of its own variation ([Variation-BR-5](../metamodel/Variation.md#variation-br-5-it-states-no-behaviour-of-its-own), [Variation-BR-6](../metamodel/Variation.md#variation-br-6-a-group-lists-two-or-more-variants-of-its-own-variation), [Variation-BR-7](../metamodel/Variation.md#variation-br-7-its-variants-and-its-groups-are-sub-bullets-each-a-pascalcase-name))
- An item says where it holds with `applies_in`, after `status`: the variation, linked, then its variants or groups in backticks, as a state follows its entity, e.g. ``- applies_in: [`Market`] `Fiscal` ``. The item holds in any of the values, and in the regions within them; `; ` separates two variations, and the item holds where both match ([Variation-BR-2](../metamodel/Variation.md#variation-br-2-a-value-in-applies_in-is-a-variant-or-a-group-of-its-variation))
- An item without `applies_in` holds everywhere; an item with it is cited only where its path runs in its variants ([BR-27](../rules/BR-27.md))
- An actor or a context says where it holds with `applies_in` too: an actor is one that the product deals with in its variants only, and takes part only where its path runs in them ([Actor-BR-3](../metamodel/Actor.md#actor-br-3-an-actor-scoped-to-variants-takes-part-only-in-them)); a context is a part of the product that exists in its variants only, and its use cases hold within them ([Context-BR-11](../metamodel/Context.md#context-br-11-its-use-cases-hold-only-within-its-scope)); the scope is in the field, and the description does not repeat it ([Variation-BR-8](../metamodel/Variation.md#variation-br-8-a-scope-by-variants-is-in-applies_in-not-in-the-description))
- An entity holds the variant of its instance in a field typed by the variation, e.g. ``market?: [`Market`]``; a value in a text is written after its variation, e.g. ``in [`Market`] `Austria` only``

## Settings

A setting is what an owner, a tenant, or a user chooses, such as a flag or the features of a plan, a field of an Entity or a ValueObject; where the product runs, such as a market, is a variant. A requirement, a business rule, a use case, or an extension that holds only under a setting says so in `applies_when`:

```markdown
## 3a. The venue lets no guest tip

1. System leaves the tip out

- applies_when: [`QRCode`].tips is `false`
- ending: back
- back_to: 4
```

- `applies_when` follows `status` and `applies_in`, and in an extension comes before its `ending`: one condition on a field, in the form of a condition in a use case, or a sub-bullet each for several, which all hold; two alternatives are two items ([SpecificationItem-BR-14](../metamodel/SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when))
- An item may have `applies_in` and `applies_when` both, and holds where both hold, e.g. in `Austria`, and while the QR code lets the guests tip
- The element of a condition is the one the behaviour runs in, e.g. the QR code that the guest scanned; a ModelElement has no `applies_when`, and a part of it that exists only under a setting says so in words
- The tool checks the form of each condition, its field, and its values, and notes a use case with no `applies_when` that cites an item with one; the overview lists, per field, what holds while it has each value
