# Issue

A problem found in the code of a [ProjectSpecification](ProjectSpecification.md), until it is fixed: not a rule, which says what must hold, not a task, which a tracker holds, and no [open question](../glossary.md#open-question), as it has nothing to decide. A file each, in `issues/` of the folder of the project, named by its ID, e.g. `issues/I-4.md`; `## Issues` of the project links each, by its title, with its subsystem, if any; the files of the subsystems hold none, so that they stay brief. Fixed, its file and its line are removed.

## Fields

| Field                    | Written | Meaning                                                                                                     |
| ------------------------ | ------- | ----------------------------------------------------------------------------------------------------------- |
| `id`                     | heading | `I-<n>`, of the series `I` of the project, reserved by `uspecs.py reserve <project> I`, cited `airs-bp3:I-4` across the hub |
| `name`                   | heading | After `: `, what is wrong, in a few words                                                                  |
| `owner`                  | bullet  | Who fixes it, a Stakeholder of the Library by their link, e.g. `[library/JaneDoe]`                          |
| `severity`               | bullet  | A `Severity` of the [enum types](EnumTypes.md): `high`, it harms users or data in production; `medium`, it costs work or risk, and has a way around; `low`, a cleanup |
| `path`                   | bullet  | The files or folders where it is, from the root of the project, in backticks, in its scope                 |
| `subsystem` (optional)   | bullet  | The subsystem it is in, linked to its file; none for the project |
| `consequence`            | bullet  | What it causes                                                                                              |
| `fix`                    | bullet  | What would fix it                                                                                           |
| `details` (optional)     | body    | As long as it needs, after the alert: how it happens, an example, what a fix would take                    |

## Rules

### Issue-BR-1: An issue is titled by its ID, with its fields in an alert

An issue is titled `# I-<n>: <what is wrong>`, in its file `I-<n>.md`; under its title, a GitHub alert holds its fields, one per line, `owner`, `severity`, `path`, `subsystem` at most, `consequence`, and `fix`, coloured by its severity as an open question is: `> [!CAUTION]` for `high`, `> [!WARNING]` for `medium` and `low`. It has no `// TODO`; `uspecs.py fix` migrates an issue of before 0.35, whose body started with `// TODO(<who>): <what would fix it>`.

- checked_by: tool
- violation: `// TODO(Order team): a dead letter for a job that keeps failing`, the first line of its body; no `> - consequence:`; `> [!WARNING]` with `> - severity: high`
- fix: `> [!CAUTION]`, `> - owner: [library/JaneDoe]`, `> - severity: high`, `> - path: …`, `> - consequence: a failing job is retried forever`, `> - fix: a dead letter for a job that keeps failing`
