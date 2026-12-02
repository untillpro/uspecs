# SimpleType

A [ModelElement](ModelElement.md) that is a single value with a format or a range, and has no parts, e.g. `PickupNumber`. It is written with `- type: SimpleType`.

- extends: [ModelElement](ModelElement.md)

## Fields

| Field    | Written | Meaning                                                                                                                   |
| -------- | ------- | ------------------------------------------------------------------------------------------------------------------------- |
| `format` | bullet  | Its [built-in type](BuiltInTypes.md), then its format or range in words, e.g. `integer, from 1 to 999, shown with 3 digits` |

## Rules

### SimpleType-BR-1: Its format starts with its built-in type

The `format` of a simple type starts with a [built-in type](BuiltInTypes.md), and words follow; a value that no built-in type fits has parts, and is a value object, with typed fields.

- checked_by: tool
- violation: `- format: 3 digits`; `- format: an open and a close time for each day`
- fix: `- format: integer, from 1 to 999, shown with 3 digits`; a value object with the fields `open: time` and `close: time`
