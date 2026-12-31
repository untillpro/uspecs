# ProductSpecification

The specification of a product, the root of a product specification, held by its root `_index.md`. Each of its collections is a folder, see [format.md](../format/product.md#files). It has no version: git keeps the versions of a specification, and a release is a tag of its repository. The version of the format that it is written in is no field of it: the `hub.yml` of its hub names it, or, when no hub names the product, the frontmatter of its `_index.md`, `specshub`, see [BR-29](../rules/BR-29.md).

- extends: [Specification](Specification.md)

## Fields

| Field                                   | Written | Meaning                                                                                                                                                                                                                                                         |
| --------------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `id`                                    | folder  | The name of its folder, in kebab-case, once among the products of its hub, e.g. `ordering`: it keys the product in the counters of its IDs, `<hub>/<product>/<series>`, and in the viewer, `<product>:<ID>`, as a project and a context are named by their folders, see [ProductSpecification-BR-1](#productspecification-br-1-its-id-is-its-folder) |
| `name`                                  | title   | The name of the product, e.g. "Kiosk & QR Ordering Platform"                                                                                                                                                                                         |
| `purpose`                               | bullet  | Why the product exists and for whom, in a few sentences                                                                                                                                                                                                         |
| `background` (optional)                 | bullet  | What led to it, e.g. the third-party applications it replaces                                                                                                                                                                                                   |
| `benchmarks` (optional)                 | bullet  | Products whose flow it follows, e.g. the McDonald's kiosk, or Luckin Coffee for order ahead and pickup                                                                                                                                                          |
| `glossary: Glossary` (optional)         | file    | `glossary.md`: the important terms that its model does not define, by the context they belong to, which are no items, see [Glossary](Glossary.md) |
| `origins: Grouped<Origin>`              | folder  | Who or what its items come from: the Stakeholders, the TargetGroups, and the ExternalSpecs, each file with its `type`, see [BR-24](../rules/BR-24.md)                                                                                                                 |
| `goals: Grouped<Goal>`                  | folder  | What it is for, and what it is not for: the ProductGoals and the ProductNonGoals, see [Goal](Goal.md)                                                                                                                                                           |
| `actors: Grouped<Actor>`                | folder  | The Roles and the ExternalSystems, each file with its `type`; the [System](System.md) is built in                                                                                                                                                  |
| `channels: Grouped<Channel>`            | folder  | Where the Roles reach it, e.g. the QR code on a table                                                                                                                                                                                                           |
| `variations: Grouped<Variation>`        | folder  | The dimensions along which it behaves differently, e.g. the market, each with its variants, see [Variation](Variation.md)                                                                                                                                       |
| `model: Model` (optional)               | folder  | The elements that two or more contexts use alike, a `Grouped<ModelElement>`, see [Model](Model.md)                                                                                                                                                                               |
| `knowledge: Grouped<Knowledge>` (optional) | folder | The facts that it relies on but does not enforce, confirmed or only assumed, see [Knowledge](Knowledge.md) |
| `normative: Grouped<BusinessRule \| ProductRequirement \| AccessRule>` (optional) | folder | The business rules, the requirements, and the access rules of the whole product, those on its architecture and on its UI and UX included, see [Normative](Normative.md); a rule about one element alone is in its file, see [BusinessRule-BR-1](BusinessRule.md#businessrule-br-1-a-rule-about-one-element-alone-is-in-its-file-any-other-at-product-level) |
| `journeys: Grouped<UseCase>`            | folder  | The [Journeys](UseCase.md#journey), whose home context is `none`                                                                                                                                                                                                 |
| `contexts: Context*`                    | folder  | Its contexts, a flat list                                                                                                                                                                                                                                       |
| `verification: Grouped<Feature>` (optional) | folder | The Features of the Scenarios of ProductRequirements, `.feature` files, see [Feature](Feature.md)                                                                                                                                       |
| `design: ProductDesign` (optional)      | folder  | How it works, apart from what it does: its design systems and the design of its channels, see [ProductDesign](ProductDesign.md)                                                                                                                                                                      |
| `deliverables: ProductDeliverables` (optional) | file | `deliverables.md`, in a hub: what the product runs on, its deliverables and the flows between them, see [ProductDeliverables](ProductDeliverables.md) |
| `product_spec_rule_sets` (optional) | bullet | In a hub, the ProductSpecRuleSets of the [Library](LibrarySpecification.md) it takes, by their names, separated by commas, e.g. `- product_spec_rule_sets: shop` |
| `spec_rules: RuleSet` (optional) | folder | `spec-rules/` at its root, in a hub: its own ProductSpecRuleSet, a [RuleSet](RuleSet.md) named by the product |

## Rules

### ProductSpecification-BR-1: Its ID is its folder

The ID of a product is the name of its folder, in kebab-case, once among the products of its hub, so that the counters of its IDs and the keys of its items in the viewer name it, and not the path of its folder, which may move.

- checked_by: tool
- violation: `specs/products/Ordering/`; `specs/products/ordering/` and `specs/legacy/ordering/` in one hub
- fix: `specs/products/ordering/`; `specs/legacy/ordering-v1/`
