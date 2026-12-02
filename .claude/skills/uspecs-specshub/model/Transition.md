# Transition

A move of an entity from one state to another, written as a sub-bullet of its `states`.

## Fields

| Field             | Written    | Meaning                                         |
| ----------------- | ---------- | ----------------------------------------------- |
| `from`            | sub-bullet | The state it leaves, in PascalCase, e.g. `Open` |
| `to`              | sub-bullet | The state it enters, e.g. `Placed`              |
| `when` (optional) | sub-bullet | What moves it, e.g. "the order is placed"       |

## Rules

### Transition-BR-1: Its form

A transition is a sub-bullet of `states`, `From -> To: when`, with the states in PascalCase.

- checked_by: tool
- violation: `- states: open to paid`
- fix: `- states:` with the sub-bullet `- Open -> Paid: the outstanding amount reaches zero`
