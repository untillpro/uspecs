# SpecificationsHub

A collection of specifications: the products, the deliverables they run on, and the projects that build them; a specification of specifications, which links each level to the one under it alone. Its root is the folder with `.specshub/`, where people and agents work on products and on the software projects that implement them, and a repository may hold several hubs. `.specshub/` holds two files alone, `hub.yml` and `repos.yml`, `.uspecs/` with `specshub.yml` before 0.24, which `uspecs.py fix` moves; the specifications sit in folders of their own, by default `specs/products/`, `specs/deliverables/`, and `specs/projects/`; the code repositories of `repos.yml` are mounted in the folder that `repos` names, each at `<repos>/<name>`, which git ignores. `uspecs.py` takes the root of the hub in place of the folder of one product, and checks every specification of it, see [format.md](../format/hub.md#root).

- extends: [Specification](Specification.md)

## Fields

| Field                                        | Written | Meaning                                                                                                                                                      |
| -------------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `name`                                       | yaml    | The name of the hub, in kebab-case, once among the hubs of its repository, e.g. `ordering`: it names the counters of the IDs of its products and its rule sets, `<hub>/<product>/<series>`, see [Reserve IDs](../SKILL.md#reserve-ids); `uspecs.py fix` adds it, from the folder of the root of the hub |
| `specshub`                                   | yaml    | The version of the format that the hub and all its specifications are written in, `specshub: "0.38"`, in `hub.yml` alone, [BR-29](../rules/BR-29.md) |
| `products: ProductSpecification*`                         | yaml    | `products:` of `hub.yml`, a list of paths from the root of the hub, required, `[]` for none: each a product specification, or a folder whose subfolders are product specifications, e.g. `specs/products` |
| `projects: ProjectSpecification*`            | yaml    | `projects:` of `hub.yml`, in the same form, required: each a project specification, or a folder of them, e.g. `specs/projects`                           |
| `deliverables: Deliverable*`                 | yaml    | `deliverables:` of `hub.yml`, in the same form, required: each a deliverable, a file, or a folder of them, e.g. `specs/deliverables`                     |
| `library: LibrarySpecification` (optional) | yaml | `library:` of `hub.yml`, one folder from the root of the hub, e.g. `specs/library`: what its products and projects share, see [LibrarySpecification](LibrarySpecification.md) |
| `repos` (optional)                           | yaml    | `repos:` of `hub.yml`, the folder where the repositories are mounted, `.repos` by default                                                               |
| `index` (optional)                           | yaml    | `index:` of `hub.yml`, the name of the index of every folder of its specifications, `_index.md` by default, or `README.md`, which GitHub shows when a folder is opened, see [BR-11](../rules/BR-11.md) |
| `repositories: Repository*`                  | yaml    | `repos:` of `repos.yml`, a list, each with `name`, the folder it is mounted in, `url`, and `default_branch`; `repos.yml` may be left out when it lists none; `uspecs.py mount` links `.repos/<name>` to the checkout of `default_branch` of a bare clone in the profile, keyed by `url`, see [format.md](../format/hub.md#root)   |

## Rules

### SpecificationsHub-BR-1: `.specshub/` holds `hub.yml` and `repos.yml` alone

`.specshub/` holds `hub.yml`, and `repos.yml` when the hub has repositories, and nothing else; `hub.yml` has `name`, in kebab-case and once among the hubs of its repository, `specshub`, `products`, `deliverables`, and `projects`, and `library`, `repos`, and `index` at most, `index` `_index.md` or `README.md`, and `repos.yml` a list `repos`, each with `name`, `url`, and `default_branch`, its name once.

- checked_by: tool
- violation: a `hub.yml` with no `projects:`; one with no `name:`, or the `name:` of another hub of the repository; a repository with no `default_branch`
- fix: `projects: []`, or the folder of the projects; `name: ordering`, which `uspecs.py fix` adds from the folder of the root; its `default_branch`, e.g. `main`

### SpecificationsHub-BR-2: Each path names specifications

Each path of `products`, `deliverables`, and `projects` is a specification of that kind, or a folder that holds at least one; a specification is reached once, by its folder or by its own path. A path of `products` is itself a product when its index has a `purpose`, or when its subfolders with an index are all folders of a product, e.g. `goals/` and `contexts/`, and none has a `purpose`; else each of its subfolders with an index is one, a new product with nothing else too, and an index of its own, e.g. `specs/products/_index.md`, only lists them.

- checked_by: tool
- violation: `products: [specs/product]`, a folder that does not exist; `specs/products` and `specs/products/shop` both
- fix: `specs/products`; one of the two

### SpecificationsHub-BR-3: A root under the mounted repositories names one

The root of a project under the folder of `repos` names a repository of `repos.yml` as the folder right under it, e.g. `.repos/shop/apps/backend/` names `shop`.

- checked_by: tool
- violation: `- root: .repos/shp/`, where `repos.yml` lists `shop`
- fix: `- root: .repos/shop/`

### SpecificationsHub-BR-4: Each level links the one under it alone

A product links its deliverables, in its `deliverables.md`, and a deliverable its projects, in `built_from`, and the project that builds it, in `built_by`; a project links no deliverable and no product, and a deliverable no product; a product links them from `deliverables.md` alone, see [ProductDeliverables-BR-2](ProductDeliverables.md#productdeliverables-br-2-the-prd-links-none-of-it). The `quote` of an open question may link any of them, as the quote goes once the question is decided ([BR-23](../rules/BR-23.md), [BR-3](../rules/BR-3.md)).

- checked_by: tool
- violation: a project with a line `- implements: [ordering](../../products/ordering/_index.md)`
- fix: the product lists the deliverable in its `deliverables.md`, and the deliverable lists the project in `built_from`
