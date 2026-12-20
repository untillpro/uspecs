# RuleSet

A folder of rules of one kind, a ProductSpecRuleSet of [ProductSpecRules](ProductSpecRule.md), a ProjectSpecRuleSet of [ProjectSpecRules](ProjectSpecRule.md), or a CodeRuleSet of [CodeRules](CodeRule.md): a rule set of the [Library](LibrarySpecification.md), named by its folder, e.g. `library/code-rules/security/`, which a product or a project takes by naming it, or, named `default`, which every product or project of its kind takes with nothing named; or the own rule set of a product, `spec-rules/` at its root, or of a project, `spec-rules/` and `code-rules/` of its folder, named by the product or the project. Its index, `_index.md`, is titled `# <Kind>: <name>`, e.g. `# Code rule set: security`, with what its rules are about, then `## Rules`, a row per rule, its ID, name, status, `when`, and file, which the checker writes; then a file per topic, `<topic>.md`, titled `# <topic>`, then `## Rules`, its rules a `###` heading each under it, so that no level of heading is skipped. A rule is cited outside its rule set by the name of the rule set, e.g. `security/CR-1`.

## Fields

| Field                     | Written | Meaning                                                                                                     |
| ------------------------- | ------- | ----------------------------------------------------------------------------------------------------------- |
| `name`                    | title   | The name of its folder in the Library, or the ID of the product or the project that owns it                  |
| `description`             | description | What its rules are about                                                                                |
| `rules: AgentRule+`     | files   | A file per topic, `<topic>.md` in kebab-case, each with its rules                                           |
| `index` (derived)         | section | `## Rules` of its index, the last section, a row per rule, which the checker writes                    |

## Rules

### RuleSet-BR-1: It holds its index and a file per topic, each with its rules

A rule set has its index, titled `# <Kind>: <name>` with its description and, last, `## Rules` as the checker writes it; and a file per topic, `<topic>.md` in kebab-case, titled, its one `##` section `## Rules`, with one rule at least, each a `###` heading under it.

- checked_by: tool
- violation: `code-rules/security/` with no `_index.md`; `Secrets.md`; a rule added and `## Rules` not written again; `### CR-1` right after `# Secrets`
- fix: `_index.md`, `# Code rule set: security`; `secrets.md`; the checker, which writes the index and puts the rules under `## Rules`
