# LibraryRule

A rule that a workspace adds to the format of SpecsHub and to the code, which an agent applies when it writes and checks when it reads: a [ProductSpecRule](ProductSpecRule.md), a [ProjectSpecRule](ProjectSpecRule.md), or a [CodeRule](CodeRule.md). It is abstract. It is a heading of a file of a [RuleCollection](RuleCollection.md), `### <PREFIX>-<n>: <statement>`, its statement a sentence, then its explanation, then its bullets; a SpecificationItem, with a status and no tracing, in the form of the rules of the MetaModel, as `Order-BR-2` is, with no `checked_by`, as an agent checks every rule of a workspace. Its number is unique in its collection, a series per collection, e.g. `CR` of `library/code-rules/security`; a new one takes it from `check.py <collection> --reserve <PREFIX>`, as two branches that add to two files of a collection would write the same ID with no conflict of git. Only an approved rule holds: `check.py --rules` lists the approved rules alone.

- extends: [SpecificationItem](SpecificationItem.md)

## Fields

| Field                     | Written | Meaning                                                                                                               |
| ------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------- |
| `id`                      | heading | `<PREFIX>-<n>`, the prefix of its kind, unique in its collection                                                      |
| `statement`               | heading | What must hold, one sentence, after the ID                                                                            |
| `explanation` (optional)  | body    | Why, in a few sentences, with the source of the rule, e.g. a decision, before the bullets                             |
| `when`                    | bullet  | The work that makes it matter, e.g. `adding a call of the backend`, so that an agent picks it from the overview       |
| `violation`               | bullet  | An example of a violation                                                                                             |
| `fix`                     | bullet  | How to fix it                                                                                                         |

## Rules

### LibraryRule-BR-1: Its form

A rule is `### <PREFIX>-<n>: <statement>`, the prefix of its collection, its number once in the collection; then its explanation, if any; then its bullets `status`, `when`, `violation`, and `fix`, each once, in that order, and nothing after them.

- checked_by: tool
- violation: `### CR-3 No secret`; `CR-1` twice in `security`; a rule with no `- fix:`
- fix: `### CR-3: No secret is in a repository`; `--reserve CR`; its `- fix:`

### LibraryRule-BR-2: It says when it applies

The `when` of a rule names the work that makes it matter, as an agent picks the rules it fetches by it, never all work.

- checked_by: tool
- violation: `- when: always`
- fix: `- when: adding a call of the backend`

### LibraryRule-BR-3: It says what nothing else does

A ProductSpecRule or a ProjectSpecRule says what the format leaves open, never what it says already, nor against it; a CodeRule says what no check of the project catches, and one that a check covers in part says only what the check misses.

- checked_by: agent
- violation: "PSR-2: Every use case has an ID", which the format requires; "CR-1: The code passes golangci-lint", which a command of the project runs
- fix: the rule removed

### LibraryRule-BR-4: It is not repeated

A rule of a collection that a product or a project takes is not written again in its own collection, which says only what it adds.

- checked_by: agent
- violation: "No secret is in the repository" in `code-rules/` of a project that takes `security`
- fix: the rule removed from the project
