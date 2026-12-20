# Lookup

A [ModelElement](ModelElement.md) that is a table of values that the product fixes, and changes only with a new version of it, such as a price list: its rows, each selected by the values of its key fields. It is written with `- type: Lookup`. Values that people change while the product runs are records of an [Entity](Entity.md), not rows of a lookup.

- extends: [ModelElement](ModelElement.md)

## Fields

| Field                | Written | Meaning                                                                                                          |
| -------------------- | ------- | ---------------------------------------------------------------------------------------------------------------- |
| `key`                | bullet  | The fields whose values, together, select one row, separated by commas, in the order that a reference gives them, e.g. `zone, size` |
| `fields: Attribute+` | bullet  | Its columns: its key fields, each typed by `one of` or by an Enum, then its values, see [Attribute](Attribute.md) |
| `rows`               | table   | Its rows: a Markdown table after its fields, a column per field, in the order of `fields`, and a row per key     |

Another item refers to a value of a lookup by the lookup, its key values in the order of `key`, and a field, in a code span, e.g. `DeliveryFees(zone, size).fee`, with each key value named under it, as the names of a formula are.

## Rules

### Lookup-BR-1: Its columns are its fields

The header of its table names its fields, in the order of `fields`, and its key fields are among them.

- checked_by: tool
- violation: a column `price` that no field names; `- key: zone, weight`, with no field `weight`
- fix: a field `price`; `weight` among its fields, or out of `key`

### Lookup-BR-2: It has one row per key

No two of its rows have the same values of its key fields.

- checked_by: tool
- violation: two rows `City`, `Large`
- fix: one of them, or another key value

### Lookup-BR-3: Each cell is a value of its field

Each cell is a value of its field: one of its values, in backticks, for a field typed by `one of`, an Enum, or a Variation, or a value of its built-in type; `-` only in an optional field.

- checked_by: tool, partly
- violation: `Citty` in `zone`; `3,00` in a `decimal, 2 decimal places`
- fix: `City`; `3.00`

### Lookup-BR-4: A row with the key `Other` holds for every value that no row names

A key field may have the value `Other`: its rows hold for every value of that field that no row with the same other key values names.

- checked_by: agent
- violation: the rows of the zones `City` and `Suburb`, and an order in the zone `Rural` that finds no row
- fix: rows of the zone `Other`, which hold for `Rural` and every zone not named
