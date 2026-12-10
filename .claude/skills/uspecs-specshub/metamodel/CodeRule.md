# CodeRule

A [LibraryRule](LibraryRule.md) about the code of a project, `CR-n`, which an agent applies when it writes the code and checks when it reads it: what no check of the project catches. It is in a rule set of `code-rules/` of the [Library](LibrarySpecification.md), which a project takes by naming it in `code_rule_sets:`, e.g. `go` or `security`, or in `code-rules/` of the folder of the project, its own, e.g. a file per subsystem. Up to about a thousand per project: an agent reads the overview of those that hold, `check.py --rules`, picks them by their `when`, and fetches those it picks. The files of a repository for agents, such as `AGENTS.md`, point to them rather than repeat them.

- extends: [LibraryRule](LibraryRule.md)

## Fields

| Field | Written | Meaning                                       |
| ----- | ------- | --------------------------------------------- |
| `id`  | heading | `CR-<n>`, e.g. `CR-3`, cited `security/CR-3` or `order-backend/CR-3` |

## Rules
