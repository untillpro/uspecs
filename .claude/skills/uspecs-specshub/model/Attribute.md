# Attribute

A field of an entity or a value object, written as a sub-bullet of its `fields`; a field whose type is an inline ValueObject has its inner fields as sub-bullets under it, see [ValueObject](ValueObject.md).

## Fields

| Field                | Written    | Meaning                                                                                                                                                                       |
| -------------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`               | sub-bullet | In snake_case, with a mark for how many values it holds: none for exactly one, `?` one or none, `+` one or more, `*` any number, e.g. `lines+`                              |
| `type`               | sub-bullet | First a link to the ModelElement or the Variation it holds, or a [built-in type](BuiltInTypes.md), then words, e.g. `integer, 1 or more`; none for an inline ValueObject      |
| `fields: Attribute*` | sub-bullet | The inner fields of an inline ValueObject, two or more, as sub-bullets under it; words may follow `: `, e.g. `vat*: one per VAT rate`                                         |

## Rules

### Attribute-BR-1: Its form

An attribute is a sub-bullet of `fields`, or an inner field, a sub-bullet of an attribute, `name: type`, with its mark after the name; each name once among the fields it is listed with. An inline ValueObject has two or more inner fields, and none of them has inner fields of its own.

- checked_by: tool
- violation: `- fields: lines+, outstanding`; `- lines (many): BillLine`; an inner field with inner fields of its own
- fix: `- fields:` with the sub-bullets `- lines+: [`BillLine`]` and `- outstanding: decimal, 2 decimal places`; the deeper part a ValueObject of its own

### Attribute-BR-2: Its type first

Its type starts with what it holds: a link to a ModelElement; a link to a [Variation](Variation.md), whose variants are then its values, e.g. ``market?: [`Market`]``; or a [built-in type](BuiltInTypes.md); words may follow, such as a range, a unit, or when it applies. A link that comes later is a condition, not its type. A field whose type is an inline ValueObject has its inner fields under it, and only words after `: `.

- checked_by: tool
- violation: `- name: text`; `- tenant: its [`Tenant`]`; `- table?: [`TableQR`] only`; `- lines*:` with nothing under it; `- vat*: [`VatTotal`]` with inner fields under it
- fix: `- name: string(40)`; `- tenant: [`Tenant`]`; `- table?: string(20), for [`TableQR`] only`; `- lines*: [`BillLine`]`, or its inner fields under it; `- vat*: one per VAT rate`, or no inner fields
