# LibrarySpecification

What the products and the projects of a [SpecificationsHub](SpecificationsHub.md) share, each taking only what it names: rule sets, several of each kind, the design systems that their channels name, and its origins, what those are read from and who owns the projects. It is the folder that `library:` of `.specshub/hub.yml` names, by default `specs/library/`, with its index, `_index.md`, titled `# Library`; each rule set is a folder of its kind, a [RuleSet](RuleSet.md), named in kebab-case. A product or a project takes the rule set `default` of each kind that holds for it, by convention, and the rule sets that it names, and nothing else of the Library applies to it; no single rule is waived, a whole rule set is left out, and `default` is never left out. Its own rules are a rule set in its folder, which adds to those it takes. Not the deliverable kind `library`, a library of code that is released on its own.

```text
specs/library/
  _index.md                       # Library, what the hub shares
  product-spec-rules/<name>/      ProductSpecRuleSet, PSR-n
  project-spec-rules/<name>/      ProjectSpecRuleSet, PJSR-n
  code-rules/<name>/              CodeRuleSet, CR-n
  design-systems/<name>/          the design systems that the channels name
  origins/                        Origin, what the design systems are read from, and who owns the projects, `library/<ID>`
```

The rules that hold for a product or a project are printed by `uspecs.py rules <path>`, upon the request of an agent, in two steps, so that it reads in full only those it needs, of up to about a thousand: the overview, a line per approved rule, its qualified ID, its name, and its `when`, by rule set, its own first; then the fetch, `uspecs.py rules <path> <ID>...`, the rules named in full; an ID that does not hold for the path, or holds but is not approved, is an error, so that no rule of a collection it does not take is applied.

- extends: [Specification](Specification.md)

## Fields

| Field                                          | Written | Meaning                                                                                                                                                           |
| ---------------------------------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `description`                                  | description | What the products and the projects of the hub share, after `# Library`                                                                                  |
| `product_spec_rules: RuleSet*`          | folder  | `product-spec-rules/`, a folder per ProductSpecRuleSet, of [ProductSpecRules](ProductSpecRule.md); a product names those it takes in `product_spec_rule_sets:` of its `_index.md` |
| `project_spec_rules: RuleSet*`          | folder  | `project-spec-rules/`, a folder per ProjectSpecRuleSet, of [ProjectSpecRules](ProjectSpecRule.md); a project names those it takes in `project_spec_rule_sets:`                  |
| `code_rules: RuleSet*`                  | folder  | `code-rules/`, a folder per CodeRuleSet, of [CodeRules](CodeRule.md), e.g. `go`, `flutter`, `security`; a project names those it takes in `code_rule_sets:`               |
| `design_systems` (optional)                    | folder  | `design-systems/<name>/`, the design systems that the channels of the products name                                                                              |
| `origins: Origin*` (optional)                  | folder  | `origins/`, a file per [Origin](Origin.md), as in `origins/` of a product, what the design systems are read from, and the Stakeholders who own the projects, each qualified as `library/<ID>`              |

## Rules

### LibrarySpecification-BR-1: It holds its index and the folders of its kinds alone

The Library holds its index, titled `# Library` with its description, and the folders `product-spec-rules/`, `project-spec-rules/`, `code-rules/`, `design-systems/`, and `origins/` alone; each folder of a kind of rules holds a folder per rule set, named in kebab-case.

- checked_by: tool
- violation: `specs/library/rules/`; `code-rules/Security/`
- fix: `code-rules/`; `code-rules/security/`

### LibrarySpecification-BR-2: A reference names a rule set of its kind

Each name of `product_spec_rule_sets:` of a product, and of `project_spec_rule_sets:` and `code_rule_sets:` of a project, is a rule set of that kind of the Library, the name of its folder, the names separated by commas.

- checked_by: tool
- violation: `- code_rule_sets: go`, with no `code-rules/go/`; `- product_spec_rule_sets:` in a project
- fix: the rule set added, or the name corrected; `- project_spec_rule_sets:`

### LibrarySpecification-BR-3: A rule set of the Library serves more than one product or project

A rule set of the Library is taken by more than one product or project, or is meant to be; what serves one alone is its own rule set, in its folder.

- checked_by: agent
- violation: `library/code-rules/order-backend/`, taken by `order-backend` alone
- fix: its rules moved into `code-rules/` of the project

### LibrarySpecification-BR-4: The rule set `default` holds for every product or project of its kind

The rule set named `default` of a kind holds for every product or project of that kind with nothing named: `product-spec-rules/default/` for every product, `project-spec-rules/default/` and `code-rules/default/` for every project; it comes first among the rule sets of the Library that hold, and is never named in `product_spec_rule_sets:`, `project_spec_rule_sets:`, or `code_rule_sets:`. A rule that does not hold for every one of them is in a rule set of its own name, which those it holds for name.

- checked_by: tool
- violation: `- code_rule_sets: default, go`; a rule about Go in `code-rules/default/`
- fix: `- code_rule_sets: go`; the rule moved to `code-rules/go/`

### LibrarySpecification-BR-5: Its origins are sources and owners

The origins of the Library, `origins/`, are files of Origins as in `origins/` of a product, each with its type, a Stakeholder or an ExternalSpec, and its ID qualified as `library/<ID>` wherever it is linked, so that it never takes the ID of an origin of a product. They are what the design systems of the Library are read from, which a component of one links as its upstreams, each ExternalSpec named by one at least; and who owns the projects of the hub, the Stakeholders that `owner` and `part_owners` of a project link ([ProjectSpecification-BR-8](ProjectSpecification.md#projectspecification-br-8-it-has-one-owner)). The file of a Stakeholder says who they are, not what they own, which each project says. They are loaded and checked with each product of the hub.

- checked_by: tool
- violation: `library/origins/POS-CODE.md` with no `- type:`; `- upstreams:` with `[POS-CODE]` in a component of `library/design-systems/shop/`; an ExternalSpec of `library/origins/` that no component names
- fix: `- type: ExternalSpec`; `[library/POS-CODE]`, linking `../../../origins/POS-CODE.md`; the upstream added to the components read from it, or the origin removed
