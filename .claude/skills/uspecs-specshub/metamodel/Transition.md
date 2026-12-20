# Transition

A move of a lifecycle of an entity from one state to another, written as a sub-bullet of its `transitions of <field>`; its states are values of the Enum of that field, see [Entity](Entity.md). A step makes it, with the state it enters as an outcome.

## Fields

| Field             | Written    | Meaning                                                            |
| ----------------- | ---------- | ------------------------------------------------------------------ |
| `from`            | sub-bullet | The state it leaves, a value of the Enum of its field, e.g. `Open` |
| `to`              | sub-bullet | The state it enters, e.g. `Placed`                                 |
| `when` (optional) | sub-bullet | What moves it, e.g. "the order is placed"                          |

## Rules

### Transition-BR-1: It is a sub-bullet `From -> To: when`, its states in PascalCase

A transition is a sub-bullet of `transitions of <field>`, `From -> To: when`, with the states in PascalCase.

- checked_by: tool
- violation: `- transitions of status: open to paid`
- fix: `- transitions of status:` with the sub-bullet `- Open -> Paid: the outstanding amount reaches zero`
