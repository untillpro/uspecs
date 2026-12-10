# Issue

A problem found in the code of a [ProjectSpecification](ProjectSpecification.md), until it is fixed: not a rule, which says what must hold, and not a task, which a tracker holds. A file each, in `issues/` of the folder of the project, named by its ID in kebab-case, e.g. `issues/journal-no-dead-letter.md`; `## Issues` of the project links each, with its subsystem, if any; the files of the subsystems hold none, so that they stay brief. Fixed, its file and its line are removed.

## Fields

| Field                    | Written | Meaning                                                                                                     |
| ------------------------ | ------- | ----------------------------------------------------------------------------------------------------------- |
| `name`                   | title   | What is wrong, in a few words                                                                               |
| `todo`                   | body    | `// TODO(<who>): <what would fix it>`, the first line of its body                                           |
| `path`                   | bullet  | The files or folders where it is, from the root of the project, in backticks, in its scope                 |
| `subsystem` (optional)   | bullet  | The subsystem it is in, linked to its file, or named when it is a line of its parent; none for the project |
| `consequence`            | bullet  | What it causes                                                                                              |
| `details` (optional)     | body    | As long as it needs, after the bullets: how it happens, an example, what a fix would take                  |

## Rules

### Issue-BR-1: An issue carries one TODO

The body of an issue starts with one `// TODO(<who>):` mark, which says what would fix it, then its bullets `path` and `consequence`, and `subsystem` at most.

- checked_by: tool
- violation: an issue with no `// TODO`; no `- consequence:`
- fix: `// TODO(Order team): a dead letter for a job that keeps failing`; `- consequence: a failing job is retried forever`
