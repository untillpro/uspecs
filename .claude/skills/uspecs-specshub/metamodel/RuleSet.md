# RuleSet

A folder of rules of one kind, a ProductSpecRuleSet of [ProductSpecRules](ProductSpecRule.md), a ProjectSpecRuleSet of [ProjectSpecRules](ProjectSpecRule.md), or a CodeRuleSet of [CodeRules](CodeRule.md): a rule set of the [Library](LibrarySpecification.md), named by its folder, e.g. `library/code-rules/security/`, which a product or a project takes by naming it; or the own rule set of a product, `spec-rules/` at its root, or of a project, `spec-rules/` and `code-rules/` of its folder, named by the product or the project. Its index, `README.md`, is titled `# <Kind>: <name>`, e.g. `# Code rule set: security`, with what its rules are about, then `## Rules`, a row per rule, its ID, name, status, `when`, and file, which `check.py --fix` writes; then a file per topic, `<topic>.md`, titled `# <topic>`, its rules a `###` heading each. A rule is cited outside its rule set by the name of the rule set, e.g. `security/CR-1`.

## Fields

| Field                     | Written | Meaning                                                                                                     |
| ------------------------- | ------- | ----------------------------------------------------------------------------------------------------------- |
| `name`                    | title   | The name of its folder in the Library, or the ID of the product or the project that owns it                  |
| `description`             | description | What its rules are about                                                                                |
| `rules: LibraryRule+`     | files   | A file per topic, `<topic>.md` in kebab-case, each with its rules                                           |
| `index` (derived)         | section | `## Rules` of its index, the last section, a row per rule, which `check.py --fix` writes                    |

## Rules

### RuleSet-BR-1: Its files

A rule set has its index, titled `# <Kind>: <name>` with its description and, last, `## Rules` as `check.py --fix` writes it; and a file per topic, `<topic>.md` in kebab-case, titled, with one rule at least, each a `###` heading, and no `##` section.

- checked_by: tool
- violation: `code-rules/security/` with no `README.md`; `Secrets.md`; a rule added and `## Rules` not written again
- fix: `README.md`, `# Code rule set: security`; `secrets.md`; `check.py --fix`
