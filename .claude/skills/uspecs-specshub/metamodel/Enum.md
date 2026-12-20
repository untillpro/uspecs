# Enum

A [ModelElement](ModelElement.md) that is exactly one of a fixed list of named values, e.g. `OrderType`, `EatIn` or `TakeAway`. It is written with `- type: Enum`. Values that only one field uses may be written in its type instead, with `one of`, see [built-in types](BuiltInTypes.md).

- extends: [ModelElement](ModelElement.md)

## Fields

| Field            | Written | Meaning                                              |
| ---------------- | ------- | ---------------------------------------------------- |
| `values: Value+` | bullet  | Its values, in PascalCase, e.g. `EatIn`, `TakeAway`  |

## Rules

### Enum-BR-1: Its values are PascalCase names, each once

The `values` of an enum are PascalCase names separated by commas, each once.

- checked_by: tool
- violation: `- values: eat_in, take_away`; `- values: EatIn, EatIn`
- fix: `- values: EatIn, TakeAway`
