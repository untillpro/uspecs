# ProjectSpecRule

A [LibraryRule](LibraryRule.md) about the specification of a project, `PJSR-n`, which an agent applies when it writes a project specification and checks when it reads one, e.g. how a project that builds an app of a platform names what it exposes. It is in a rule set of `project-spec-rules/` of the [Library](LibrarySpecification.md), which a project takes by naming it in `project_spec_rule_sets:`, or in `spec-rules/` of the folder of the project, its own. `PJSR`, not `JSR`, which is known as the Java Specification Request.

- extends: [LibraryRule](LibraryRule.md)

## Fields

| Field | Written | Meaning                                     |
| ----- | ------- | ------------------------------------------- |
| `id`  | heading | `PJSR-<n>`, e.g. `PJSR-1`, cited `shop/PJSR-1` |

## Rules
