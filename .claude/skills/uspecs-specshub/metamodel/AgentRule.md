# AgentRule

A rule for agents, which a specifications hub adds to the format of SpecsHub and to the code, and which an agent applies when it writes and checks when it reads, as no tool does: a [ProductSpecRule](ProductSpecRule.md), a [ProjectSpecRule](ProjectSpecRule.md), or a [CodeRule](CodeRule.md). It is abstract. Not a rule of the format, `BR-n` or `<Element>-BR-n`, which says how a specification is written, and not a [BusinessRule](BusinessRule.md) of a product, which says how its business works. It is a heading of a file of a [RuleSet](RuleSet.md), `### <PREFIX>-<n>: <statement>`, its statement a sentence, then its explanation, then its bullets; a SpecificationItem, with a status and no tracing, in the form of the rules of the MetaModel, as `Order-BR-2` is, with no `checked_by`, as an agent checks every rule of a hub. Its number is unique in its rule set, a series per rule set, e.g. `CR` of `library/code-rules/security`; a new one takes it from `uspecs.py reserve <rule set> <PREFIX>`, as two branches that add to two files of a collection would write the same ID with no conflict of git. Only an approved rule holds: `uspecs.py rules` lists the approved rules alone, and `uspecs.py approve <rule set>` approves the proposed rules of a rule set once the person says they are agreed, those of the IDs alone when it names some.

- extends: [SpecificationItem](SpecificationItem.md)

## Fields

| Field                     | Written | Meaning                                                                                                               |
| ------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------- |
| `id`                      | heading | `<PREFIX>-<n>`, the prefix of its kind, unique in its rule set                                                      |
| `statement`               | heading | What must hold, one sentence, after the ID                                                                            |
| `explanation` (optional)  | body    | Why, in a few sentences, with the source of the rule, e.g. a decision, before the bullets                             |
| `when`                    | bullet  | The work that makes it matter, e.g. `adding a call of the backend`, so that an agent picks it from the overview       |
| `violation`               | bullet  | An example of a violation                                                                                             |
| `fix`                     | bullet  | How to fix it                                                                                                         |

## Rules

### AgentRule-BR-1: It is a `###` statement, its explanation, and its bullets `status`, `when`, `violation`, and `fix`

A rule is `### <PREFIX>-<n>: <statement>`, under `## Rules` of the file of its topic, the prefix of its rule set, its number once in the rule set; then its explanation, if any; then its bullets `status`, `when`, `violation`, and `fix`, each once, in that order, and nothing after them.

- checked_by: tool
- violation: `### CR-3 No secret`; `CR-1` twice in `security`; a rule with no `- fix:`
- fix: `### CR-3: No secret is in a repository`; `uspecs.py reserve <rule set> CR`; its `- fix:`

### AgentRule-BR-2: It says when it applies

The `when` of a rule names the work that makes it matter, as an agent picks the rules it fetches by it, never all work.

- checked_by: tool
- violation: `- when: always`
- fix: `- when: adding a call of the backend`

### AgentRule-BR-3: It says what nothing else does

A rule says what nothing else says already, nor against it: not the format, which a ProductSpecRule or a ProjectSpecRule only extends where it leaves something open; not a check of `## Checks` of the project, which a CodeRule only completes, one that a check covers in part saying only what the check misses; not the project specification or a subsystem of it, where the structure lives, what a component is, where it is, and what it uses, which is no rule; not an item of a product, a business rule or a use case; and not a rule of a rule set that the product or the project takes, [AgentRule-BR-4](#agentrule-br-4-it-repeats-no-rule-of-a-rule-set-that-is-taken). A rule is a constraint that the structure cannot show, where a developer or an author can go wrong while the result looks fine, e.g. a function that compiles and fails on its first call, or a time that is right in one zone alone.

- checked_by: agent
- violation: "PSR-2: Every use case has an ID", which the format requires; "CR-1: The code passes golangci-lint", which a check of the project runs; "CR-10: The tables of the orders are in the schema of the shop, which the schema of each market inherits", which the components of the project say, and which the compiler would refuse otherwise
- fix: the rule removed; a fact of the structure that it carried written into the project specification or its subsystem

### AgentRule-BR-4: It repeats no rule of a rule set that is taken

A rule of a rule set that a product or a project takes is not written again in its own rule set, which says only what it adds.

- checked_by: agent
- violation: "No secret is in the repository" in `code-rules/` of a project that takes `security`
- fix: the rule removed from the project
