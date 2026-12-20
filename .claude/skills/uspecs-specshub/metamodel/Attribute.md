# Attribute

A field of an entity or a value object, written as a sub-bullet of its `fields`; a field whose type is an inline ValueObject has its inner fields as sub-bullets under it, see [ValueObject](ValueObject.md).

A field that follows from others is computed by a [BusinessRule](BusinessRule.md), a rule of its element or one in `normative/`: `computed by` and the link of the rule, in the words after its type, e.g. ``payment: one of `Unpaid`, `PartlyPaid`, `Paid`, computed by [BillLine-BR-1]``, or ``status: one of `Open`, `PartlyPaid`, `Paid`, computed by [Bill-BR-1]``. The rule says how, in words, as a formula, or as a decision table whose `→` column is the field. No step writes it; a lifecycle that a rule computes is moved by steps only by its transitions, see [Entity](Entity.md).

## Fields

| Field                | Written    | Meaning                                                                                                                                                                       |
| -------------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`               | sub-bullet | In snake_case, with a mark for how many values it holds: none for exactly one, `?` one or none, `+` one or more, `*` any number, e.g. `lines+`                              |
| `type`               | sub-bullet | First a link to the ModelElement or the Variation it holds, or a [built-in type](BuiltInTypes.md), then words, e.g. `integer, 1 or more`; none for an inline ValueObject      |
| `fields: Attribute*` | sub-bullet | The inner fields of an inline ValueObject, two or more, as sub-bullets under it; words may follow `: `, e.g. `vat*: one per VAT rate`                                         |

## Rules

### Attribute-BR-1: It is a sub-bullet `name: type`, its name once among its fields

An attribute is a sub-bullet of `fields`, or an inner field, a sub-bullet of an attribute, `name: type`, with its mark after the name; each name once among the fields it is listed with. An inline ValueObject has two or more inner fields, and none of them has inner fields of its own.

- checked_by: tool
- violation: `- fields: lines+, outstanding`; `- lines (many): BillLine`; an inner field with inner fields of its own
- fix: `- fields:` with the sub-bullets `- lines+: [`BillLine`]` and `- outstanding: decimal, 2 decimal places`; the deeper part a ValueObject of its own

### Attribute-BR-2: Its type starts with what it holds

Its type starts with what it holds: a link to a ModelElement; a link to a [Variation](Variation.md), whose variants are then its values, e.g. ``market?: [`Market`]``; or a [built-in type](BuiltInTypes.md); words may follow, such as a range, a unit, or when it applies. A link that comes later is a condition, not its type. A field whose type is an inline ValueObject has its inner fields under it, and only words after `: `.

- checked_by: tool
- violation: `- name: text`; `- tenant: its [`Tenant`]`; `- table?: [`TableQR`] only`; `- lines*:` with nothing under it; `- vat*: [`VatTotal`]` with inner fields under it
- fix: `- name: string(40)`; `- tenant: [`Tenant`]`; `- table?: string(20), for [`TableQR`] only`; `- lines*: [`BillLine`]`, or its inner fields under it; `- vat*: one per VAT rate`, or no inner fields

### Attribute-BR-3: A field that follows from others names the rule that computes it

A field that follows from others says the rule that computes it, `computed by` and a link to a BusinessRule; no step writes it, so no outcome names it, and a step moves a lifecycle that a rule computes only by one of its transitions.

- checked_by: tool, partly
- violation: `- outstanding: decimal, 2 decimal places, its running total less what is paid`; `- outstanding: decimal, computed by [Bill]`; an outcome `[`Bill`].outstanding`, where a rule computes it; an outcome `[`Order`] `Served``, which only the rule of its `status` gives
- fix: `- outstanding: decimal, 2 decimal places, computed by [Bill-BR-1]`, with the rule `Bill-BR-1`; no such outcome; the step that changes what the rule reads, e.g. `[`BillLine`].paid_pieces`, or `[`OrderLine`] `Served``
