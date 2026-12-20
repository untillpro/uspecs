# ValueObject

A [ModelElement](ModelElement.md) of two or more fields that together are one value; two are equal when all their fields are equal. It is written with `- type: ValueObject`. It has no owner: it has no identity, and belongs to what holds it.

A ValueObject that only one element holds, and that no other item names, may be written inline: its fields as sub-bullets of the field that holds it, with no file, no ID, and no name, as an inner class of Java is written inside its class, e.g. `opening_hours+: one per day` with `- day: one of `Monday`, …` and `- open: time` under it, see [Attribute](Attribute.md). Its fields are its inner fields; it has two or more, as any ValueObject, and none of them is an inline ValueObject in turn. A ValueObject that two or more elements hold, or that another item names, such as one that a step names, is a file of its own, which they link.

- extends: [ModelElement](ModelElement.md)

## Fields

| Field                | Written | Meaning                                                    |
| -------------------- | ------- | ---------------------------------------------------------- |
| `fields: Attribute+` | bullet  | Its fields, two at least, see [Attribute](Attribute.md)    |

## Rules

### ValueObject-BR-1: It has two or more fields

A value object has two or more fields.

- checked_by: tool
- violation: a value object `Amount` with one field `cents`
- fix: a simple type `Amount`, or a second field, `currency`
