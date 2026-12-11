# Format

How a SpecsHub specification is written in files. The elements and their fields are in [the MetaModel](metamodel/README.md), one file each; this file says where they go and how they are written, and links the [rules](rules/README.md) it relies on.

## Files

A product specification is a folder, its root `_index.md` the ProductSpecification; the name of the folder, in kebab-case and once among the products of the hub, is the ID of the product ([ProductSpecification-BR-1](metamodel/ProductSpecification.md#productspecification-br-1-its-id-is-its-folder)). Every collection written `folder` in [the MetaModel](metamodel/README.md), such as `goals` of the [ProductSpecification](metamodel/ProductSpecification.md) and `uc` of a [Context](metamodel/Context.md), is a folder, and every folder has an `_index.md`, its document, its index, so that a reader tells it from the `README.md` of a repository or of the code ([BR-11](rules/BR-11.md)). A collection whose items are files of its folder is a [Grouped](metamodel/Grouped.md): its _index.md lists each item once, and groups them, when the person asks, under headers, see [Groups](#groups).

```text
<product>/
  _index.md              ProductSpecification, after the frontmatter with the version of the format, `specshub`
  glossary.md            optional: the important terms that the model does not define, by context
  .overview.md           generated: the overview for readers
  .coverage.md           written by the agent: how far the specification covers its sources
  origins/
    _index.md            index: the Stakeholders and the ExternalSpecs, by group
    ProductManagement.md a Stakeholder, `- type: Stakeholder`
    PRD.md               an ExternalSpec, `- type: ExternalSpec`
  goals/
    _index.md            index: the ProductGoals and the ProductNonGoals
    G-1.md               a ProductGoal
    NG-1.md              a ProductNonGoal
  actors/
    _index.md            index: the Roles, the RoleGroups, and the ExternalSystems, by group
    TableGuest.md        a Role, `- type: Role`
    FrontOfHouse.md      a RoleGroup, `- type: RoleGroup`
    POS.md               an ExternalSystem, `- type: ExternalSystem`
  channels/              Channels: _index.md and TableQR.md
  variations/            Variations: _index.md and Market.md
  model/
    _index.md            index of its elements, by group
    Money.md             a ModelElement that two or more contexts use alike
  knowledge/
    _index.md            index of its items, by group
    KB-1.md              a Knowledge item
  normative/
    _index.md            index of its items, by group
    BR-1.md              a BusinessRule
    R-1.md               a ProductRequirement
    R-ARCH-1.md          a ProductRequirement on the architecture, in the group Architecture
    R-UX-1.md            a ProductRequirement on the UI and UX, in the group UI and UX
    AR-1.md              an AccessRule, with its entity grants
  journeys/
    _index.md            index
    UC-1.md              a Journey
  contexts/
    _index.md            index
    <context>/
      _index.md          Context
      model/             ModelElements: _index.md and Bill.md
      uc/
        _index.md        index
        UC-12.md         a use case, with its paths, steps and UCRequirements
      verification/
        _index.md        index: its .feature files, by group
        <feature>.feature
  verification/
    _index.md            index: its .feature files and its Reviews, by group
    <feature>.feature    Scenarios of ProductRequirements
    RV-1.md              a Review
  design/                how the product works, apart from what it does, see Design below
  deliverables.md        optional, in a workspace: what the product runs on, see Deliverables below
  spec-rules/            optional, in a workspace: its own ProductSpecRuleSet, see Library below
    _index.md            contents
    ds/                  the shared DesignSystem: _index.md, its tokens, styles, and scripts, and components/; and .specshub/, generated: the viewer that the pages of the anatomy link
    channels/
      _index.md          contents: a folder per channel
      TableQR/           the design of a channel of kind `ui`: _index.md, Shell.md, its navigation map, ds/, its own DesignSystem, and ic/, its interaction contexts
```

- These are the only files and folders of a specification, and a folder that would be empty is left out ([BR-12](rules/BR-12.md), [BR-20](rules/BR-20.md))
- The root `_index.md` starts with frontmatter, the version of the specification format it is written in, the one in the frontmatter of the `SKILL.md` that writes it; no other file has frontmatter ([BR-29](rules/BR-29.md)):

  ```markdown
  ---
  specshub: 0.7
  ---

  # Kiosk & QR Ordering Platform
  ```
- Each item of a collection has a file of its own, named by its ID, e.g. `G-1.md`, `UC-12.md`, or `TableGuest.md` ([BR-13](rules/BR-13.md))
- The folders of the root follow the groups of [Tracing](metamodel/TraceableItem.md#traceableitem-br-2-links-follow-tracing): `goals/` for the Goals, `knowledge/` for the Knowledge, `normative/` for the Normative items at product level, and `verification/` for the VerificationCases at product level. They come in the order of Tracing, with the language of the product, `actors/`, `channels/`, `variations/`, and `model/`, before the Knowledge: where the items come from and what the product is for, then its terms, then the facts it relies on, its statements, its behaviour, and their verification; the glossary comes first of all, right after the overview, as a reader reads it first
- A folder of several types is one list, and the column Type of its `_index.md` tells them apart. The prefix of an ID tells its type, e.g. `G-` and `NG-` in `goals/`; an actor, an origin, and a ModelElement, whose IDs are names, say their type in `- type:`, e.g. `- type: Role` ([BR-24](rules/BR-24.md))
- A folder of items groups them in its _index.md, see [Groups](#groups), and may hold subfolders, each written as the folder itself, e.g. `normative/payment-provider/`, named in lowercase kebab-case, only when the person asks; a group comes first ([BR-25](rules/BR-25.md)); the ID of an item depends neither on its group nor on its subfolder ([BR-26](rules/BR-26.md))
- A folder has a short name, a word for what it holds, e.g. `goals`, `normative`, `uc`; the collections inside one item, such as `paths` and `steps`, are written in its file

## Workspace

A specifications hub is a collection of specifications, its products, the deliverables they run on, and the projects that build them ([SpecificationsHub](metamodel/SpecificationsHub.md)); a uspecs workspace is the repository that holds one, with `.uspecs/` at its root: its specifications, the code repositories it works on, mounted in it, and the code of its own, if any. `uspecs.py` takes its root, checks `.uspecs/`, then every specification it names, and prints the errors by their paths from the root. See the [example](examples/shop/README.md).

```text
<workspace>/
  .uspecs/
    specshub.yml         the name of the hub, the version of the format, and the paths of the specifications
    repos.yml            optional: the code repositories, mounted in .repos/
  specs/
    products/
      <product>/         a product specification, see Files
    deliverables/
      <deliverable>.md   a deliverable, see Deliverables
    projects/
      <project>/         a project specification, see Project specification
    library/             optional: what the products and the projects share, see Library
  .repos/                ignored by git: a link per repository of repos.yml, to its checkout in the profile, or a clone of its own
    <repository>/
```

- `specshub.yml` has `name`, the name of the hub, in kebab-case, once among the hubs of its repository, which names the counters of the IDs of its products and its rule sets, see [Reserve IDs](SKILL.md#reserve-ids); `specshub`, the version of the format, as the root `_index.md` of a product names it ([BR-29](rules/BR-29.md)); and `products`, `deliverables`, and `projects`, each required, each a list of paths from the root of the workspace, `[]` for none; a path is a specification, or a folder whose subfolders are specifications of that kind; `repos`, the folder where the repositories are mounted, is `.repos` unless it says otherwise, and `index`, the name of the index of every folder, `_index.md` unless it names `README.md` ([BR-11](rules/BR-11.md)) ([SpecificationsHub-BR-1](metamodel/SpecificationsHub.md#specificationshub-br-1-its-files), [SpecificationsHub-BR-2](metamodel/SpecificationsHub.md#specificationshub-br-2-each-path-names-specifications)):

  ```yaml
  name: ordering
  specshub: "0.21"
  products: [specs/products]
  deliverables: [specs/deliverables]
  projects: [specs/projects, specs/tools/linter]
  library: specs/library
  ```

- `repos.yml` lists the repositories, a name each, the folder it is mounted in, with its `url` and its `default_branch`; the root of a project under `.repos/` names one of them right under it ([SpecificationsHub-BR-3](metamodel/SpecificationsHub.md#specificationshub-br-3-a-root-under-the-mounted-repositories-names-one)):

  ```yaml
  repos:
    - name: shop
      url: https://example.com/shop.git
      default_branch: main
  ```

- `uspecs.py mount <workspace> [name...]` mounts the repositories: a bare clone of each in the profile, one per URL, which every hub and every checkout of the machine shares, `~/.local/share/uspecs/repos/<host>/<owner>/<repo>.git`, or under `$XDG_DATA_HOME` when it is set; the checkout of its default branch beside it, `<repo>/<default_branch>`, a worktree of the clone; and `.repos/<name>` a link to that checkout, a junction on Windows, a symbolic link elsewhere; a clone already in `.repos/<name>`, a folder of its own, is left as it is; a second run fetches and makes what is missing; with `--pull`, it moves each checkout of a default branch forward to `origin`, a fast-forward, when nothing in it is changed, as every workspace of the machine reads it
- `uspecs.py branch <workspace> <branch>` starts a change: a worktree of the repository of the workspace on the branch, `<repo>/<branch>` in the profile, made from the checkout it is run in, with its repositories mounted, each linked to its default branch; `uspecs.py branch <workspace> <branch> <repo>...`, run in that worktree, gives the repositories that the change touches a worktree on the branch, `<repo>/<branch>`, and points their links to it; the name of the branch is given, never chosen; a slash in it is a folder; a clone of its own is not branched
- `uspecs.py repos <workspace>` lists the repositories, the workspace's own first, `.`, how each is mounted, `link`, `branch <name>`, `clone`, or `not mounted`, and the projects in it; `uspecs.py repos <workspace> <name>`, or `uspecs.py repos <workspace> .`, the folders and files of that repository that no project covers
- The checks of a project that read its code, its paths and its scope, run when the code is there; a repository that is not mounted is a note
- Each level links the one under it alone: a product its deliverables, in its `deliverables.md`, a deliverable its projects, in `built_from` and `built_by`; a project links no deliverable and no product, a deliverable no product ([SpecificationsHub-BR-4](metamodel/SpecificationsHub.md#specificationshub-br-4-each-level-links-the-one-under-it-alone))

## Deliverables

A deliverable is what is delivered and runs, or is installed, a file of `specs/deliverables/` ([Deliverable](metamodel/Deliverable.md)); a product says what it runs on in `deliverables.md`, at its root ([ProductDeliverables](metamodel/ProductDeliverables.md)), which no other file of the product links ([ProductDeliverables-BR-2](metamodel/ProductDeliverables.md#productdeliverables-br-2-the-prd-links-none-of-it)).

- A deliverable has its title, its ID, its description, and its bullets alone ([Deliverable-BR-1](metamodel/Deliverable.md#deliverable-br-1-its-file)):

  ```markdown
  # order-server

  The server of ordering at the table: the API that the QR app of the guests calls.

  - kind: server_app
  - delivered: a Docker image, `shop/order-server`
  - built_from: [order-backend](../projects/order-backend/order-backend.md)
  - built_by: [order-devops](../projects/order-devops/order-devops.md)
  ```

- `deliverables.md` is `# Deliverables`, then `## Overview`, a section per concern with its flows, and `## Deliverables`, a line per deliverable, linked, then the channels of the product it provides, after `; channels:`, each channel provided by one at least ([ProductDeliverables-BR-3](metamodel/ProductDeliverables.md#productdeliverables-br-3-each-channel-is-provided-by-a-deliverable)); a node of a flow is a deliverable, an actor, or an external system of the product, by its ID, or a node of the class `technology` ([ProductDeliverables-BR-1](metamodel/ProductDeliverables.md#productdeliverables-br-1-its-nodes-are-known)):

  ````markdown
  # Deliverables

  ## Overview

  Ordering runs on one server app, which the QR app of the guests calls.

  ## Ordering

  The orders of a table, from the guest to the POS.

  ```mermaid
  flowchart TD
    guest(["TableGuest"]):::business
    server["order-server"]:::application
    pos["POS"]:::external
    guest -->|orders| server
    server -->|orders| pos
    classDef business fill:#FFFFB5,color:#333
    classDef application fill:#B5FFFF,color:#333
    classDef external fill:#B5FFFF,color:#333,stroke-dasharray:5 5
  ```

  ## Deliverables

  - [order-server](../../deliverables/order-server.md): takes the orders of the tables; channels: TableQR
  ````

## Project specification

A project specification is the index of a software project for whoever develops it, brief, see [ProjectSpecification](metamodel/ProjectSpecification.md), [Subsystem](metamodel/Subsystem.md), and [Issue](metamodel/Issue.md):

```text
<project>/
  <project>.md           ProjectSpecification, the root subsystem
  subsystems/
    payments.md          a Subsystem with subsystems or flows of its own
  issues/
    charge-no-dead-letter.md   an Issue
  code-rules/            its own CodeRuleSet, see Library
  spec-rules/            its own ProjectSpecRuleSet, see Library
```

- Its file is its ID, in kebab-case, its title too; its description says what it is for; its bullets are `root`, `stack`, `owner`, and `docs`, `project_spec_rule_sets`, and `code_rule_sets` at most; then its sections, each optional but `## Components`, in this order: `## Scope`, `## Requires`, `## Commands`, `## Checks`, `## Components`, `## Subsystems`, `## Flows`, `## Issues`, `## Exposes`, `## Uses` ([ProjectSpecification-BR-1](metamodel/ProjectSpecification.md#projectspecification-br-1-its-file))
- A component or a subsystem is a line, its name, its paths from the root of the project in backticks, and what it does; a subsystem with a file is linked; a use is a project of the workspace, linked, or a system marked `(external)` ([ProjectSpecification-BR-4](metamodel/ProjectSpecification.md#projectspecification-br-4-it-uses-projects-of-the-workspace)):

  ````markdown
  # order-backend

  The backend of ordering at the table: it keeps the open tab of each table, sends its orders to the POS, and settles its bill.

  - root: `code/backend/`
  - stack: Go, net/http
  - owner: Ordering team

  ## Scope

  ```gitignore
  !tools/
  ```

  ## Requires

  - Go, `go`: builds and tests it, its version in `go.mod`

  ## Checks

  - `go vet ./...`: the mistakes that the compiler lets through; on `*.go`
  - `go test ./...`: its tests; on `*.go`, `go.mod`

  ## Components

  - Tabs, `tabs/`: keeps the open tab of each table and its orders

  ## Subsystems

  - [Payments](subsystems/payments.md), `payments/`: settles the bill of a table through the payment provider

  ## Issues

  - [A refused charge is retried forever](issues/charge-no-dead-letter.md), [Payments](subsystems/payments.md)

  ## Uses

  - Payment provider (external): charges, and the webhooks of their results
  ````

- `## Checks` is what every change of the project passes before it is done, in order: a line each, the command in backticks, run from the root, and what it covers, then optionally ``; config `<file>` `` and ``; on `<pattern>`, ...``, the files that trigger it, in the syntax of the scope, any change of the project with none; a tool of `## Requires` that a check runs names its command after a comma, in backticks ([ProjectSpecification-BR-5](metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass))
- `uspecs.py run <workspace>` runs them: it takes the files changed in each repository since the default branch, with those not committed, maps each to its project by the scopes, finds the commands of `## Requires` on the PATH, and runs every check that a file changed triggers, from the root of its project, stopping at the first that fails; `--base <ref>`, or `USPECS_BASE`, in place of the default branch, e.g. `--base HEAD` for the changes not committed alone; `uspecs.py run <workspace> <project>...` every check of the projects named
- A file of a subsystem has its title, its description, `- path:`, and `## Components`, `## Subsystems`, and `## Flows` at most; a flow is a Mermaid `flowchart TD` whose nodes are defined above it ([Subsystem-BR-2](metamodel/Subsystem.md#subsystem-br-2-its-nodes-are-defined-above-it))
- An issue starts its body with one `// TODO(<who>):`, then `- path:`, `- subsystem:` at most, and `- consequence:` ([Issue-BR-1](metamodel/Issue.md#issue-br-1-an-issue-carries-one-todo))

## Library

The Library is what the products and the projects of a workspace share, each taking what it names, at the folder that `library:` of `specshub.yml` names, see [LibrarySpecification](metamodel/LibrarySpecification.md), [RuleSet](metamodel/RuleSet.md), and [AgentRule](metamodel/AgentRule.md):

```text
specs/library/
  _index.md                 # Library, and what the workspace shares
  product-spec-rules/
    <rule set>/             ProductSpecRuleSet, PSR-n
      _index.md             # Product specification rule set: <rule set>, and ## Rules, written by the checker
      <topic>.md            # <topic>, then ## Rules, and a ### heading per rule under it
  project-spec-rules/<rule set>/     ProjectSpecRuleSet, PJSR-n
  code-rules/<rule set>/             CodeRuleSet, CR-n
  design-systems/<name>/             the design systems that the channels name, each as `design/ds/` of a product
```

- The rule set `default` of each kind holds for every product or project of that kind with nothing named, `product-spec-rules/default/` for every product, `project-spec-rules/default/` and `code-rules/default/` for every project, and is never named ([LibrarySpecification-BR-4](metamodel/LibrarySpecification.md#libraryspecification-br-4-default-holds-for-all))
- A product names the rule sets it takes in `- product_spec_rule_sets:` of its `_index.md`, a project in `- project_spec_rule_sets:` and `- code_rule_sets:`, by their names, separated by commas, e.g. `- code_rule_sets: security, go`, each a rule set of its kind ([LibrarySpecification-BR-2](metamodel/LibrarySpecification.md#libraryspecification-br-2-a-reference-names-a-rule-set-of-its-kind)); its own rules are a rule set in its folder, `spec-rules/` of a product or a project, and `code-rules/` of a project, its index titled by its kind and its ID, e.g. `# Code rule set: order-backend`
- A rule is a heading under `## Rules` of the file of its topic, its ID, a series per rule set, and its statement, then its explanation, then its bullets ([AgentRule-BR-1](metamodel/AgentRule.md#agentrule-br-1-its-form), [AgentRule-BR-2](metamodel/AgentRule.md#agentrule-br-2-it-says-when-it-applies)):

  ```markdown
  # Secrets

  ## Rules

  ### CR-1: No secret is in a repository

  A secret comes from the environment, or from the secrets of the CI; one committed by mistake is revoked, not only removed.

  - status: approved
  - when: adding configuration, a workflow, or a credential
  - violation: a token of a registry in a workflow
  - fix: the token read from the secrets of the CI, and revoked
  ```

- A design system of the Library is the shared design system of each product that names it in `- ds: <name>` of `design/_index.md`, in place of its `design/ds/`, see [Design](#design) and [Design-BR-2](metamodel/Design.md#design-br-2-it-names-a-design-system-of-the-library-once); its tokens have a profile per channel of kind `ui` of each such product, and the themes and the layouts their shells name, and it links no item of a product, its components with no upstreams of one ([DesignSystem-BR-5](metamodel/DesignSystem.md#designsystem-br-5-one-of-the-library-links-no-product)); the checker writes its `tokens.css` whole, the same for each product
- `uspecs.py rules <product or project>` prints the approved rules that hold for it, a line each, its own rule sets first; `uspecs.py rules <path> security/CR-1 ...` prints those rules in full, and an ID that does not hold, or is not approved, is an error
- `uspecs.py reserve <rule set> CR` reserves the next number of a rule set, after the highest that its files hold, its counter keyed by the hub, e.g. `ordering/library/code-rules/security/CR`; the checker writes, for a workspace, `## Rules` of the index of every rule set ([RuleSet-BR-1](metamodel/RuleSet.md#ruleset-br-1-its-files))

## Overview

`.overview.md` is one page for readers, such as a CEO, who do not follow the files one by one. The checker writes it from the files, see [SKILL.md](SKILL.md#verify), and the root `_index.md` links to it ([BR-18](rules/BR-18.md)). Its name starts with a dot: the checker reads no dot-file ([BR-12](rules/BR-12.md)), and a search with `rg` skips it, so that it finds each item in its own file only.

The other files that the checker writes for readers are in a folder `.specshub/`, where they are needed, and the checker reads none of them either: the viewer of the pages of the anatomy, `anatomy.css` and `anatomy.js`, in the shared design system, `design/ds/.specshub/`, or `.specshub/` of the design system of the Library that the shells name, see [Design](#design).

It holds the sections below. Each item is linked, the heading of each section links to the file it comes from, the first section of a folder opens with the sentence of its index, which defines what the folder holds, e.g. "A channel is a medium that the product provides, …", and a table sorted by context has the context in its first column:

- The fields of the ProductSpecification
- The goals and non-goals
- The actors, as `actors/` groups them: those in no group, then a subsection per group of its index, with what it holds, then per subfolder, in the order of its `## Contents`, with the sentence of its index; each with a table of its Roles, with who they are, their needs, their channels, and the use cases they are the primary actor of and act in, and a table of its external systems, with what they are, the channels they call, and the use cases where they serve the product, where Roles use them, and where they call the product; then a diagram of the Roles that specialize another Role, with that Role
- The channels, as a table of their IDs, descriptions, and the actors of their channel grants
- The variations, a table each: per variant, the variant it is within, its groups, the actors and the contexts scoped to it, when some are, the items scoped to it, and the extensions that name it, with those it gets from a group or from the variant it is within; then a table of its groups, with their variants, actors, contexts, items, and extensions
- The contexts, as a table of their responsibility and use cases; the context map, from what each context exposes, in two graphs, with no arrow for the elements of the product: the exposed entities, and the Conformist value types, the candidates for the model of the product ([Model-BR-5](metamodel/Model.md#model-br-5-what-no-context-defines)), each arrow labeled with the two elements that the downstream links in the most files, then `+N` for the rest, and the arrows of mutually dependent contexts in red where the arrow back is in the same graph, and everywhere when no graph has both; for each foundation context, one that more than 4 other contexts link, two diagrams of its own, one per graph, which take its arrows out of the two graphs; to review, the mutually dependent contexts, each direction with the elements it uses and the items that link them ([Context-BR-10](metamodel/Context.md#context-br-10-mutually-dependent-contexts)); and the channels that the use cases of each context name
- The Journeys, as a table of their IDs, names, and the contexts their steps reach, in the order they reach them; then, to review, the use cases that no Journey names, and the channels of none of the use cases that Journeys name
- The state flow: for each state of an Entity, the use cases whose steps set it, as an outcome, or the rule that gives it, and the use cases whose precondition names it
- The use cases of each context, as a table of their context, primary actors, channels, goals, and status
- The business rules at product level, as a table of their sources, the items they apply at, and their status, without the rules of the elements; and the Knowledge, each fact assumed, confirmed, or refuted
- The domain model, as a table of the ModelElements, those of the product first, by subfolder and group, then those of each context, then by ID, with their type and definition
- The open questions: a table of every `// TODO` mark, sorted by where its item lives, the Product, the model of the product, the Journeys, then each context, then in the order of the items; with the item, the Stakeholder who answers, the question, and its proposed answer, if any
- The approved items that rely on proposed Knowledge, as risks; then the deferred items, and the rejected items, without the rules of the elements

## Coverage

`.coverage.md` says how far the specification covers its sources: what they hold that it does not, and why. The agent writes it while it creates, transforms, or checks the specification, see [SKILL.md](guides/gaps.md); the checker reads no dot-file and never writes this one ([BR-12](rules/BR-12.md)), so it may hold `- [ ]` items, links, and free text.

```markdown
# Coverage of Kiosk & QR Ordering Platform

How far this specification covers its sources, as the agent notes it. The gaps of the model below are an input to the next version of specshub. An item is checked once it is done, or dropped with a word why.

## Sources

- [PRD](origins/PRD.md) 1.0 of 2026-01-15: ordering on the open tab of a table, R-QR-2; checking and paying its bill, R-QR-8 to R-QR-13

## Gaps of the model

- [ ] What the receipt of a paid bill shows has no element that types it: its lines, its total, its tip, and its VAT
  - Seen in: R-QR-13, the hosted receipt and the emailed receipt
  - Rule: none; a ModelElement has fields, not the sections and totals of a document
  - Workaround: UC-TAB-3-R1 says where the receipt goes, not what it shows
  - Change: a kind of ModelElement for a document, with its sections and computed fields

## Left out

- [ ] §5, the system architecture, which is technical design

## Not converted yet

- [ ] Ordering at the kiosk, and ahead for pickup
```

The [example](examples/shop/specs/products/ordering/.coverage.md) of the skill has one in full.

- Its title is `Coverage of` and the name of the product; under it, the sentence that its gaps are an input to the next version of SpecsHub
- Its sections come in this order, each left out when it has no item:
  - `## Sources`: the sources that the specification is made from, see [Sources](guides/sources.md), each with its version or commit, and the parts taken, cited by items or not; then a `- [ ]` per source found out of date, with what is out of date and where
  - `## Gaps of the model`: what the MetaModel cannot express, see [Gaps of the model](guides/gaps.md): the gap, then `Seen in`, `Rule`, by its qualified ID or none, `Workaround`, and `Change`, the change to the skill that would close it
  - `## Left out`: content of the sources that is not a PRD, such as technical design, an operational procedure, or a test hook of one environment, until it has another home
  - `## Not converted yet`: the parts of the sources that the specification does not hold yet
- Each item is a `- [ ]`, checked once it is done, or dropped with a word why; a checked item stays, as a record, until the person removes it

## Glossary

`glossary.md`, optional, beside the root `_index.md`, holds the important terms that the model does not define, for a reader who meets them in the prose or the sources ([Glossary](metamodel/Glossary.md)): a `##` per section, `## Product` first, then a context each, by its ID, and a `###` per [Term](metamodel/Term.md), which is no item. A term that a use case reads or writes is a ModelElement instead ([Term-BR-3](metamodel/Term.md#term-br-3-neither-data-nor-behaviour)). A term that a source defines in a glossary of its own, e.g. the terms of SpecsHub in the glossary of the skill, has as its entry the link of its heading there, alone, in a glossary of an ExternalSpec of the specification, whose `url` holds it, a folder of the same repository or a URL at a commit ([Term-BR-4](metamodel/Term.md#term-br-4-a-term-of-an-external-glossary)).

```markdown
# Glossary

The important terms of the specification that its model does not define, by the context they belong to.

## Product

### Order ahead

Ordering before the guest is at the venue, to pick the order up when it is ready (PRD 1.0).

## payment

### Open bill

[`Bill`]

### Tap to Pay

// TODO([ProductManagement]): what does the guest tap, and on which device?
```

- An entry is the definition of the term, in a sentence or two, with where it comes from; the link of the item that the term names otherwise, alone; or a `// TODO` while the sources do not say
- An action is defined in a sentence with the link of its use case, never its steps
- Prose writes a term plainly, and may link its heading, `[order ahead](glossary.md#order-ahead)`; the checker checks that the heading exists

## _index.md

The index of a folder is `_index.md`, or `README.md` in a hub whose `specshub.yml` names it in `index:` ([BR-11](rules/BR-11.md)). Every `_index.md` says what its folder holds, in a sentence right after its title ([BR-28](rules/BR-28.md)), lists the files and folders next to it, so that a reader can go down from the root to every file ([BR-17](rules/BR-17.md)), and holds only the sections below ([BR-15](rules/BR-15.md), [BR-19](rules/BR-19.md)). Its sections are named in words, capitalized, as the collections in the file of an item are. It takes one of two forms:

- **Content**: it holds items. The root holds the ProductSpecification, and a context folder its Context; their descriptions say what the folder holds
  - The `#` title of a context is its ID, the name of its folder, e.g. `# payments` ([Context-BR-1](metamodel/Context.md#context-br-1-its-title-is-its-folder)); its ModelElements are files in its `model/` folder, see [Model elements](#model-elements); after its `- status:`, `- exposes:` lists the elements that other contexts may link, e.g. `` - exposes: [`Location`], [`QRCode`] `` ([Context-BR-8](metamodel/Context.md#context-br-8-only-what-another-context-exposes))
  - When files or folders sit next to it, such as the folders of the root, `model/`, `uc/`, and `verification/` of a context, or the subfolders of a folder of items, it lists them under `## Contents`, before its other `##` sections: one inline link each, labelled with the `#` title of its target, in the order of the tree above, then `: ` and the first sentence of what its target holds, e.g. `- [Channels](channels/_index.md): a channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API`. The checker writes this section
- **Index**: it lists every item of its folder exactly once
  - Its title, e.g. `# Channels`, then a sentence that says what the folder holds, then an optional body. For a folder of a fixed type, such as `actors/`, `variations/`, or `uc/`, the checker writes the sentence of the skill when there is none, e.g. "A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API."; it never overwrites one that is written, and replaces the sentence it wrote before, which said what the folder holds rather than defining it. A subfolder has no sentence of the skill: its author writes one, e.g. "The facts about the payment provider that the product relies on."
  - Its items in no group under `## Items` while it has no group, and `## Ungrouped` once it has one, after `## Contents`, if any; then its groups, see [Groups](#groups)
  - The folder of one type, `channels/`, `variations/`, `model/`, `knowledge/`, `journeys/`, and `uc/`: a table of items by ID, with their name and status, the primary actor of a use case, the type and definition of a ModelElement, and the variants and groups of a Variation
  - The folder of several types, `origins/`, `goals/`, `actors/`, `normative/`, and the `verification/` of the product: the same table, with a column Type, e.g. `Rule`, `Requirement`, `Access rule`; a `.feature` file is a row, its link and the name of its Feature, as in the `verification/` of a context
  - The checker writes these tables, in place of the sections per type that it wrote before
  - The `#` title of the index of a subfolder names it in words, e.g. `# Payment provider` ([BR-25](rules/BR-25.md))
  - `contexts/`: one bullet per context, the link, then what the context is about, e.g. `` - [`payments`] Paying the bill of a table ``

## Groups

A folder of items, a [Grouped](metamodel/Grouped.md), groups its items in its _index.md, when the person asks ([Grouped-BR-2](metamodel/Grouped.md#grouped-br-2-groups-and-subfolders-when-the-person-asks)): a group is a header, its name, `: `, and what it holds ([Group-BR-2](metamodel/Group.md#group-br-2-a-group-says-what-it-holds)), a group within it a `###`, and a group within that a `####`, three levels at most ([Group-BR-1](metamodel/Group.md#group-br-1-three-levels)), each with the table of its items. The person places the row of each item, and the checker writes its columns: the index, not the file of the item, says its group.

```markdown
# Rules and requirements

A business rule is a rule of the business that the product enforces, ...

## Ungrouped

| ID     | Type | Name                      | Status   |
| ------ | ---- | ------------------------- | -------- |
| [BR-2] | Rule | Open tab for table orders | approved |

## Architecture: what the product is built on, and how it is deployed

| ID         | Type        | Name         | Status   |
| ---------- | ----------- | ------------ | -------- |
| [R-ARCH-1] | Requirement | No card data | approved |

### Payment: how the product takes payments

#### Provider: what the product takes from the payment provider

| ID         | Type        | Name                    | Status   |
| ---------- | ----------- | ----------------------- | -------- |
| [R-PAY-11] | Requirement | Refunds by the provider | approved |
```

- Every item is a row once: under `## Items` while the folder has no group, `## Ungrouped` once it has one, or in the table of one group ([Grouped-BR-1](metamodel/Grouped.md#grouped-br-1-each-item-once)); the checker adds a new item to `## Items` or `## Ungrouped`, and the agent moves its row into the group it belongs to
- A group holds its table, and may hold a paragraph before it
- To move an item, move its row; its file and its ID stay ([BR-26](rules/BR-26.md))
- An agent reads an index with `uspecs.py index`: every folder of items with its groups, then the rows of one folder or group, a page at a time, see [What to read](SKILL.md#what-to-read); a folder may hold up to about 1000 items, the files that the page of a folder of GitHub lists, and the checker notes one that holds more
- A group is shown by its name, and addressed by its path, its name in lowercase kebab-case, e.g. `normative/pos` for `## POS: …`, unique among the groups of its folder ([Group-BR-3](metamodel/Group.md#group-br-3-a-name-unique-as-a-path))
- A subfolder is a Grouped of its own, with its index and its groups, listed under `## Contents`; a group comes first, and a subfolder only when the person asks ([BR-25](rules/BR-25.md)); a folder holds groups or subfolders, not both ([Grouped-BR-3](metamodel/Grouped.md#grouped-br-3-groups-or-subfolders-not-both))

## Items

An item is a heading, an optional description, its fields, and an optional body; the file of an item holds nothing else ([BR-14](rules/BR-14.md), [BR-16](rules/BR-16.md)).

- **Heading**: its ID, then `: ` and its name when it has one, e.g. `# BR-3: One payment per bill`, `# KioskGuest: Kiosk guest`, `### UC-12-R1: Lines with their tips`, or the ID alone, e.g. `# Kiosk`, `# Bill` ([SpecificationItem-BR-4](metamodel/SpecificationItem.md#specificationitem-br-4-the-title-of-an-item))
  - The `#` title of a file is the item it holds, e.g. `# BR-3: One payment per bill`, `# UC-12: Pay the bill`, `# payments`, or the name of the product
  - Only a heading takes the colon. A step that names a use case, a row of `## Items`, and an entry of `## Contents` write the link, then the name, e.g. `2. [UC-7] Place the order`, since a line that starts with `[UC-7]:` is a link definition
  - A collection field of an item in the same file, such as `requirements` of a use case or `rules` of a ModelElement, is a heading one level below the item, named after the field and capitalized, e.g. `## Requirements`, `## Rules`, with its items one level below it
  - A heading holds no formatting, and no links except the upstreams of a path, so its anchor stays plain
- **Description**: the first paragraph, right after the heading and before the fields: what the item is, in a sentence or two ([SpecificationItem-BR-5](metamodel/SpecificationItem.md#specificationitem-br-5-the-description-comes-first)). The indexes and the overview show it where they describe an item, such as the definition of a ModelElement, or who an Actor is
  - A goal, a non-goal, a business rule, a requirement, or a Knowledge item is a statement, e.g. `# BR-3: One payment per bill`, then "A bill is paid only once." ([SpecificationItem-BR-6](metamodel/SpecificationItem.md#specificationitem-br-6-a-statement-has-a-name-and-a-description))
- **Fields**: bullets after the description, `- field: value`, in the order of the tables of the MetaModel, the inherited `upstreams` and `status` first; every item writes its status, a Scenario as a tag, e.g. `@proposed` ([SpecificationItem-BR-11](metamodel/SpecificationItem.md#specificationitem-br-11-the-status-is-written), [SpecificationItem-BR-7](metamodel/SpecificationItem.md#specificationitem-br-7-a-field-is-one-bullet), [SpecificationItem-BR-8](metamodel/SpecificationItem.md#specificationitem-br-8-the-fields-of-its-type), [SpecificationItem-BR-9](metamodel/SpecificationItem.md#specificationitem-br-9-the-values-of-the-fields))
  - A reference is a link, and a collection of references is a list of links separated by commas, e.g. `- channels: [`Kiosk`], [`TableQR`]`
  - An enum value is written bare, e.g. `- status: approved`
  - `applies_in` follows `status`, and on an actor or a context, their other fields: the variation, linked, then its variants or groups in backticks, e.g. ``- applies_in: [`Market`] `Germany`, `Austria` ``, see [Variations](#variations)
  - `applies_when` follows `status` and `applies_in`, on a requirement, a business rule, a use case, or an extension: a condition on a field, or a sub-bullet each, which all hold, e.g. ``- applies_when: [`QRCode`].tips is `true` ``, see [Settings](#settings)
- **Body**: free text after the fields, such as the reasons, the details, an example, or `// TODO` marks

The file of an item, `normative/BR-3.md`, and the index of its folder, `normative/_index.md`:

```markdown
# BR-3: One payment per bill

A bill is paid only once.

- upstreams: [ProductManagement]
- status: approved

A second payment of a closed bill is rejected, whatever the channel.

[ProductManagement]: ../origins/ProductManagement.md
```

```markdown
# Rules and requirements

A business rule is a rule of the business that the product enforces, and a requirement is what the product must do.

## Items

| ID     | Type | Name                 | Status   |
| ------ | ---- | -------------------- | -------- |
| [BR-3] | Rule | One payment per bill | approved |

[BR-3]: BR-3.md
```

### Upstreams

The form of the `upstreams` field ([Upstream-BR-2](metamodel/Upstream.md#upstream-br-2-how-upstreams-are-written)):

- `- upstreams:` lists the items upstream as links, e.g. `- upstreams: [G-1], [BR-3]`
- A `part` names one part of the document, or several, separated by commas, e.g. `part: R-QR-9, R-QR-10, R-QR-11` for the requirements that the steps of one use case state
- An upstream with a `part` or a `description` is a sub-bullet, with its fields below it:

```markdown
# R-38: Allergens of every article

Allergen information is shown for every article.

- upstreams:
  - [EU-FIC]
    - part: Art. 9(1)(c)
    - description: Allergens of prepared food must be shown
  - [PRD]
    - part: R-POS-4
- status: approved
```

- A rule that is a decision table states what it decides, "as the table says", and has the table after its fields: a column per condition, headed by the field or the variation it tests and the element that holds it, e.g. `` `zone` of the [`Order`] ``, then a column per outcome, headed with `→`; a row per case, each cell a value in backticks, `-` for any value, or `not` before a value for any other; rows that overlap give the same outcome, and a bullet under the table says so, e.g.:

  | `zone` of the [`Order`] | `total` of the [`Order`] | → delivery fee |
  | ----------------------- | ------------------------ | -------------- |
  | `City`                  | 30 or more               | none           |
  | `City`                  | less than 30             | 3.00           |
  | not `City`              | -                        | 5.00           |

- A table may be read by its first row instead, the bullet "The first row that matches gives the outcome" under it: its rows in order, the first that matches decides, and they may overlap
- A rule that a field is `computed by` is checked by the tool when it is a decision table: its column `→` is that field, `` → `status` of the [`Bill`] ``, each cell a value of it; a condition is headed by a field of an element after the fields of its path, `` `lines.payment` of the [`Bill`] ``, and over a collection a cell starts with `all`, `any`, or `none`, then values joined by `or`; every case of the conditions matches a row, and where none does, a field that only its rule gives is an error, and a lifecycle that steps also move stays as it is, listed for the author to confirm ([Attribute-BR-3](metamodel/Attribute.md#attribute-br-3-computed-by-its-rule), [BusinessRule-BR-4](metamodel/BusinessRule.md#businessrule-br-4-a-decision-table-that-computes-a-field)), e.g.:

  | `lines.payment` of the [`Bill`]  | → `status` of the [`Bill`] |
  | -------------------------------- | -------------------------- |
  | all `Paid`                       | `Paid`                     |
  | none `Paid` or `PartlyPaid`      | `Open`                     |
  | -                                | `PartlyPaid`               |

  - The first row that matches gives the outcome

- A formula is a code span, in the statement of a rule or in a cell of its table, e.g. `price * quantity - discount`; each name in it is defined in a bullet under it, as a field of a linked element or a value of a lookup, e.g. "`discount`: the discount of the [`Order`]", and an example with numbers from the source follows it, which a Scenario can take later
- A value of a lookup is the lookup, its key values in the order of its `key`, and a field, in a code span, e.g. `DeliveryFees(zone, size).fee`, each key value named under it as the names of a formula are ([Lookup](metamodel/Lookup.md))
- An access rule, `normative/AR-1.md`, has `## Entity grants` after its fields, with an entity grant each, a `###` item: a description only for a nuance, then its status, its `actors`, its scope in `entities`, `all`, contexts, entity groups, Entities, or fields, as outcomes name them, what a broad scope leaves out in `except`, its `operations`, of `see`, `change`, `create`, and `delete`, and the condition under which it holds in `when`, in the form of a condition ([AccessRule](metamodel/AccessRule.md), [EntityGrant](metamodel/EntityGrant.md)), e.g.:

  ```markdown
  # AR-1: Kiosk guests

  What a guest may do at a kiosk.

  - upstreams: [ProductManagement]
  - status: approved

  ## Entity grants

  ### AR-1-1: The ordering of the table

  - status: approved
  - actors: [`KioskGuest`]
  - entities: [`ordering`]
  - except: [`Cart`].discount
  - operations: see, change, create

  ### AR-1-2: A discount, with a code

  A kiosk guest sets a discount only with a code that the venue gave out.

  - status: approved
  - actors: [`KioskGuest`]
  - entities: [`Cart`].discount
  - operations: change
  ```

- A channel, `channels/Kiosk.md`, has `## Channel grants` after its fields, with a channel grant each, a `###` item `Kiosk-CG-1`: its status, its `actors`, who may use the channel, and, when only under a condition, its `when`; every channel has one at least, as a channel is used only by the actors of its channel grants, and a channel grant restricts no data ([ChannelGrant](metamodel/ChannelGrant.md)), e.g.:

  ```markdown
  # KitchenScreen

  The screen of the kitchen, where the cooks prepare the orders.

  - status: approved
  - kind: ui

  ## Channel grants

  ### KitchenScreen-CG-1: Waiters with the permission

  - status: approved
  - actors: [`Waiter`]
  - when: [`staff/Waiter`].permissions has `UseKitchenScreen`
  ```

## Model elements

The ModelElements of a context, or of the product, are its model: a file each in its `model/` folder, named by the ID of the element, with its definition as its description, then its type, its fields, its body, and its own rules. The `_index.md` of `model/` indexes them, with their type and definition. Three files of `contexts/payments/model/`:

```markdown
# Bill

The POS view of the open tab of a table, with its paid and outstanding amounts.

- status: approved
- type: Entity
- identity: its table; one bill per [`OpenTab`]
- fields:
  - lines+: [`BillLine`]
  - outstanding: decimal, 2 decimal places, read live from the POS
  - status: [`BillStatus`]
- transitions of status:
  - Open -> Paid: the outstanding amount reaches zero

## Rules

### Bill-BR-1: Never negative

The outstanding amount of a bill is never below zero.

- upstreams: [ProductManagement]
- status: approved
```

```markdown
# BillLine

One ordered article on a [`Bill`], with how many of its pieces are paid.

- status: approved
- type: Entity
- identity: its line on the bill
- owner: [`Bill`]
- fields:
  - article: string(100), as the POS bill names it
  - quantity: integer, 1 or more
```

```markdown
# BillStatus

Where a bill is in its payment.

- status: approved
- type: Enum
- values: Open, Paid
```

- `fields` and `transitions of <field>` have their entries as sub-bullets ([Attribute-BR-1](metamodel/Attribute.md#attribute-br-1-its-form), [Transition-BR-1](metamodel/Transition.md#transition-br-1-its-form))
  - A field is `name: type`, with the mark after the name: none for exactly one, `?` one or none, `+` one or more, `*` any number. The type starts with a link to a ModelElement, a link to a [Variation](metamodel/Variation.md), whose variants are then its values, or a [built-in type](metamodel/BuiltInTypes.md), such as `string(40)`, `text(500)`, `image(2 MB)`, `integer`, `decimal`, `bool`, `date`, `time`, `datetime`, `duration`, or ``one of `Clean`, `Classic` ``; words may follow, e.g. `quantity: integer, 1 or more` ([Attribute-BR-2](metamodel/Attribute.md#attribute-br-2-its-type-first))
  - A field whose type is an inline ValueObject has its inner fields as sub-bullets under it, two or more, and only words after `: `, e.g. `opening_hours+: one per day` with `- day: one of `Monday`, …` and `- open: time` under it; an inner field has none of its own. A ValueObject that two or more elements hold, or that another item names, is a file of its own ([ValueObject](metamodel/ValueObject.md), [Attribute-BR-1](metamodel/Attribute.md#attribute-br-1-its-form), [Attribute-BR-2](metamodel/Attribute.md#attribute-br-2-its-type-first))
  - A transition is `From -> To: when`, with the states in PascalCase
- The lifecycle of an entity is a field of one value whose type is an Enum, named in the words of the business, e.g. `status: [`BillStatus`]`, its values the states, and `transitions of status` under the fields says what moves it; an entity may have two lifecycles, each a field of its own Enum ([Entity-BR-3](metamodel/Entity.md#entity-br-3-its-lifecycle-is-a-field), [Entity-BR-4](metamodel/Entity.md#entity-br-4-every-state-is-reached))
- A field that follows from others is `computed by` its rule, a BusinessRule of its element or in `normative/`, in the words after its type, e.g. `total: decimal, 2 decimal places, computed by [Order-BR-1]`; no step writes it, and a step moves a lifecycle that a rule computes only by its transitions, so that it keeps its state where its rule gives none ([Attribute-BR-3](metamodel/Attribute.md#attribute-br-3-computed-by-its-rule))
- `owner` is written in the file of the part, an entity, and names the entity that owns it, the root of an aggregate, which holds it by a field: `- owner: [`Bill`]` in `BillLine`, and `lines+: [`BillLine`]` in `Bill`; the parts are created and removed with their owner ([Entity-BR-1](metamodel/Entity.md#entity-br-1-its-owner), [Entity-BR-2](metamodel/Entity.md#entity-br-2-held-by-its-owner))
- `values` are PascalCase names separated by commas ([Enum-BR-1](metamodel/Enum.md#enum-br-1-its-values))
- The `format` of a simple type starts with a built-in type, e.g. `format: integer, from 1 to 999, shown with 3 digits`; a value with parts is a value object ([SimpleType-BR-1](metamodel/SimpleType.md#simpletype-br-1-its-format-starts-with-its-built-in-type))
- A value or a state is written in backticks, e.g. `EatIn` ([ModelElement-BR-1](metamodel/ModelElement.md#modelelement-br-1-a-value-or-a-state-is-not-linked))
- `## Rules` holds the rules of the element, each a `###` BusinessRule with the ID `<Element>-BR-n`, numbered from 1 in the element, and the fields of a BusinessRule; each says what a valid value or state of the element is, and links no other element than those its fields hold. A rule that names another element, or says who does what or when, is in `normative/` ([BusinessRule-BR-1](metamodel/BusinessRule.md#businessrule-br-1-at-product-level-or-in-its-element), [BusinessRule-BR-3](metamodel/BusinessRule.md#businessrule-br-3-a-rule-of-an-element-is-about-it-alone))
- A document that the product prints or sends, such as a receipt, a report, or an email, is the Entity it records, or a ValueObject when it is not kept: its fields are what it shows, in the order it shows them; a part that repeats is an inline ValueObject, or a ValueObject of its own, and a computed field is `computed by` its rule, e.g. `total: decimal, 2 decimal places, computed by [Receipt-BR-1]`. Its layout is a UIUXConstraint, and the language it is in a Requirement
- A Role whose people the product keeps as records, such as staff with a name, a code, and permissions, has an Entity in each context that keeps them, which the Role names, one per context, e.g. `- kept_as: [`staff/Waiter`]` in `VenueStaff`; a field links that Entity, never the Role, e.g. `served_by: [`staff/Waiter`]` ([Role-BR-3](metamodel/Role.md#role-br-3-kept-as-an-entity))
- Entities of one context that use cases manage together, or that grants cover together, are an entity group, `- type: EntityGroup`, with `- members:`, two or more Entities of its context, named by a plural or collective noun, e.g. `# MenuItems: Menu items` with `- members: [`Article`], [`Course`]` ([EntityGroup-BR-1](metamodel/EntityGroup.md#entitygroup-br-1-two-or-more-entities-of-its-context), [EntityGroup-BR-2](metamodel/EntityGroup.md#entitygroup-br-2-named-for-its-members))
- A table of values that the product fixes, and changes only with a new version, such as a price list, is a lookup, `- type: Lookup`: its key fields in `- key:`, its fields, then its rows in a table, a column per field, in their order; a key field typed by `one of` or an Enum, with `Other` for the values that no row names; never a rule per row, and never an Entity, whose records people change while the product runs ([Lookup-BR-1](metamodel/Lookup.md#lookup-br-1-its-columns-are-its-fields) to [Lookup-BR-4](metamodel/Lookup.md#lookup-br-4-other-for-the-rest)), e.g.:

  ```markdown
  # DeliveryFees

  The delivery fee of an order, by its zone and its size.

  - status: approved
  - type: Lookup
  - key: zone, size
  - fields:
    - zone: one of `City`, `Other`
    - size: one of `Small`, `Large`
    - fee: decimal, 2 decimal places

  | zone    | size    | fee  |
  | ------- | ------- | ---- |
  | `City`  | `Small` | 3.00 |
  | `City`  | `Large` | 5.00 |
  | `Other` | `Small` | 6.00 |
  | `Other` | `Large` | 9.00 |
  ```

The model of the product, `model/` at the root, holds the value types that two or more contexts use alike, and whose meaning none of them defines, see [Model](metamodel/Model.md). Its elements are written as those of a context, and on top: no Entity ([Model-BR-1](metamodel/Model.md#model-br-1-no-entity)), nothing of a context linked ([Model-BR-2](metamodel/Model.md#model-br-2-it-depends-on-no-context)), each linked by two or more contexts ([Model-BR-3](metamodel/Model.md#model-br-3-two-contexts-at-least)), and an ID that no context uses ([Model-BR-4](metamodel/Model.md#model-br-4-an-id-of-its-own)).

- A context links an element of the product as any element, e.g. `` - price: [`Money`] ``
- Every such element starts in `model/` itself, in no group; a group of its index, or a subfolder such as `model/money/`, groups them only when the person asks ([Grouped-BR-2](metamodel/Grouped.md#grouped-br-2-groups-and-subfolders-when-the-person-asks), [BR-25](rules/BR-25.md)), and the ID of an element depends neither on its group nor on its subfolder ([BR-26](rules/BR-26.md))

## Use cases

A use case file, `contexts/payments/uc/UC-12.md`:

```markdown
# UC-12: Pay the bill

- upstreams: [G-2]
- status: approved
- primary_actor: [`TableGuest`]
- channels: [`TableQR`]
- precondition: The guest's table has an open [`Bill`]
- success_guarantee: The [`Bill`] is paid and closed in the POS
- minimal_guarantee: No [`Payment`] is taken twice

## main

1. [`TableGuest`] asks for the [`Bill`]
2. System shows the [`Bill`] ([UC-12-R1])
3. [`TableGuest`] pays by card ([R-PAY-1], [R-PAY-2], [KB-4])
4. System sets the [`Bill`] to `Paid`, so it can't be paid again ([BR-3])
   - outcomes: [`Bill`] `Paid`

- ending: success

## 3a. Payment is declined ([R-PAY-4])

1. System shows why the [`Payment`] was declined

- ending: back
- back_to: 3

## Requirements

### UC-12-R1: Lines with their tips

The bill shows each line with its tip.

- upstreams: [R-POS-1]
- status: approved

[G-2]: ../../../goals/G-2.md
[`TableGuest`]: ../../../actors/TableGuest.md
[`TableQR`]: ../../../channels/TableQR.md
[`Bill`]: ../model/Bill.md
[`Payment`]: ../model/Payment.md
[UC-12-R1]: #uc-12-r1-lines-with-their-tips
[R-PAY-1]: ../../../normative/R-PAY-1.md
[R-PAY-2]: ../../../normative/R-PAY-2.md
[R-PAY-4]: ../../../normative/R-PAY-4.md
[KB-4]: ../../../knowledge/payment-provider/KB-4.md
[BR-3]: ../../../normative/BR-3.md
[R-POS-1]: ../../../normative/R-POS-1.md
```

- The fields of the use case follow its title; `home_context` and `verification` are derived
- No extension for a write that breaks a field of a ModelElement or a business rule: the System refuses it, and nothing changes, as the model says already, e.g. no "The name is missing" when `name` of the Entity has no mark; the step cites the rule where it applies ([UseCase](metamodel/UseCase.md))
- Creating, viewing, changing, and deleting the records of one Entity is one use case, `Manage` and its records, e.g. "Manage the menu items", with a path for each, unless one of them has a flow of its own ([UseCase-BR-19](metamodel/UseCase.md#usecase-br-19-create-view-change-and-delete-in-one-use-case)); over an entity group, its steps and outcomes link the group, e.g. `new [`MenuItems`]`
- Who may do what:
  - The primary actor is the Role that may perform the use case, with the Roles that specialize it; a use case that several Roles perform has a RoleGroup as its primary actor and as the actor of its steps, e.g. `FrontOfHouse` ([UseCase](metamodel/UseCase.md), [RoleGroup](metamodel/RoleGroup.md))
  - What a Role may do within it, the entity grants of an access rule say, once an entity grant names the Role: deny by default, each request of the Role covered by a grant; a default grant, over `all` or contexts, is cited nowhere, and a narrow grant, over entity groups, Entities, or fields, is cited at the requests it enables, a step of the actor whose operation is read from the answer of the System ([EntityGrant-BR-2](metamodel/EntityGrant.md#entitygrant-br-2-covered-and-cited-when-narrow))
  - A permission granted to one person, such as to give refunds, is a value of a field of the Entity that their Role is kept as, e.g. `permissions*: [`Permission`]` of `staff/Waiter`; a narrow entity grant enables what it guards, with the condition in its `when`, e.g. ``- when: [`staff/Waiter`].permissions has `Refund` ``, and the default grant of the Role leaves it out, by `except` ([EntityGrant-BR-3](metamodel/EntityGrant.md#entitygrant-br-3-no-grant-that-another-covers)); a refusal is an extension of the request
  - The scope of a Role, such as a venue, is in its description and in the Entities, e.g. "a waiter of a venue"; where the product keeps the data of a venue is technical design
- The steps are at the level of intent, alternating the request of the actor and the answer of the System, e.g. "[`Waiter`] selects a [`Table`]", not "requests the list" and "picks one", details of the user interface; a list has a step of its own only when it is restricted differently from opening a record
- `channels` is left out when the use case runs on no channel: its Roles act only on ExternalSystems, no ExternalSystem calls the product in it, and it shows nothing itself ([UseCase-BR-11](metamodel/UseCase.md#usecase-br-11-its-channels))
- A state in the precondition or the guarantees is in backticks, with its Entity linked in the same field, e.g. "The [`Bill`] is `Paid`", and so is a value of one of the fields of an Entity or a ValueObject, e.g. "A new [`ordering/Order`] of the type `TakeAway`"; a condition on one field writes the field after its element, and its values after `is`, e.g. "[`Article`].available is `false`", in the precondition, the guarantees, a step, or the description of any item, where the heading of an extension says it in words; `is not` for every value but those, `has` and `has no` for a field of several values, e.g. "[`QRCode`].features has no `Payment`", and `all of`, `any of`, or `none of` before a path through a collection, e.g. "all of [`Bill`].lines.payment is `Paid`" ([UseCase-BR-15](metamodel/UseCase.md#usecase-br-15-a-state-or-a-value-with-its-element))
- Each path is a `##` heading ([UseCase-BR-8](metamodel/UseCase.md#usecase-br-8-its-paths), [Path-BR-1](metamodel/Path.md#path-br-1-its-heading)):
  - `## main` for the main success scenario
  - `## <label>. <condition>` for an extension, with Cockburn's label: the step it is anchored at, then a letter, e.g. `## 3a. Payment is declined`
  - `## *a. <condition>` for an extension that can happen at any step, e.g. `## *a. Guest is inactive`; its steps are `*a1`, `*a2`, and its ID is `UC-12-*a`
  - // TODO: the labels of an extension anchored at a range of steps
- The upstreams of a path follow its heading, in parentheses
- The steps are a numbered list, from 1 in every path ([Path-BR-3](metamodel/Path.md#path-br-3-its-steps)). The label of a step is its number in the main success scenario, e.g. `3`, and the label of its extension then its number in an extension, e.g. `3a1`
- An ActionStep is one sentence: its actor, a linked Actor or `System`, then what it does ([ActionStep-BR-1](metamodel/ActionStep.md#actionstep-br-1-one-actor-doing-one-thing), [ActionStep-BR-2](metamodel/ActionStep.md#actionstep-br-2-it-starts-with-its-actor)). Its upstreams follow at the end, in parentheses: Normative items at product level, or UCRequirements of this use case
  - The System is written `System`, with no link; a step of an ExternalSystem names the channel of the product that it calls, and never the System, e.g. "[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]"; what an ExternalSystem returns to the System is part of the step of the System, e.g. "System reads the catalog from the [`POS`]" ([ActionStep-BR-7](metamodel/ActionStep.md#actionstep-br-7-its-combination-of-actors))
  - An ActionStep that writes Entities has `- outcomes:` as a sub-bullet, indented under it: the Entities it writes, separated by commas, each a link and, when it moves into a state, the state in backticks, e.g. `- outcomes: [`Bill`] `Paid`` ([ActionStep-BR-10](metamodel/ActionStep.md#actionstep-br-10-its-outcomes-are-what-it-writes), [Outcome-BR-1](metamodel/Outcome.md#outcome-br-1-how-outcomes-are-written))
  - An outcome may name the fields it writes, after the link and before the state: one after a dot, two or more in parentheses after a dot, e.g. `- outcomes: [`Bill`].tip`, `- outcomes: [`Bill`].(lines, guests) `Open``; the fields that the step sets, never those `computed by` a rule, such as a total; of an Entity with two lifecycles, the field of the one it moves, e.g. `- outcomes: [`Order`].payment `Paid``; with none, the sentence of the step says which fields change ([Outcome-BR-1](metamodel/Outcome.md#outcome-br-1-how-outcomes-are-written), [Outcome-BR-4](metamodel/Outcome.md#outcome-br-4-fields-of-its-entity))
  - An outcome that creates its Entity has `new` before the link, and one that deletes it `deleted`, with no fields and no state, e.g. `- outcomes: new [`Bill`] `Open``, `- outcomes: deleted [`Voucher`]`; one that moves into a state that no transition enters and no rule gives creates its Entity ([Outcome-BR-5](metamodel/Outcome.md#outcome-br-5-new-and-deleted))
- A ReferenceStep is the link to the use case it names, then that use case's name, e.g. `2. [UC-7] Place the order` ([ReferenceStep-BR-1](metamodel/ReferenceStep.md#referencestep-br-1-it-names-a-use-case-by-its-name))
- After the steps of a path, `- ending:` with `success`, `fail`, or `back`; with `back`, `- back_to:` the label of a step of the main success scenario ([Path-BR-4](metamodel/Path.md#path-br-4-its-ending))
- `## Requirements` holds the UCRequirements, each a `###` item; a use case has no `## Rules` ([UseCase-BR-8](metamodel/UseCase.md#usecase-br-8-its-paths))
- A Journey, in `journeys/`, is written the same way, with ReferenceSteps only ([UseCase-BR-5](metamodel/UseCase.md#usecase-br-5-a-journey-has-only-referencesteps))
- An extension that runs in some variants only has `- applies_in:` before its `- ending:`, and its heading names them in words, since a heading holds no links but its upstreams, e.g. `## 4b. In Austria, with a fiscal device, the payment is signed ([BR-13])`, see [Variations](#variations)

## Variations

A Variation is a file in `variations/`, named by its ID, e.g. `Market.md`, with its variants as sub-bullets, a region nested under its variant, and its groups. The `_index.md` of `variations/` indexes them, with their variants and groups.

```markdown
# Market

The market of a venue: a country, or a region of one.

- status: approved
- variants:
  - Germany
  - Austria
  - Spain
    - BasqueCountry: the provinces of Araba, Bizkaia, and Gipuzkoa
- groups:
  - Fiscal: Germany, Austria
```

- A variant, or a group, is a PascalCase name, then `: ` and words if any, each name once in the variation; a variant states no behaviour, and a group lists two or more variants of its own variation ([Variation-BR-5](metamodel/Variation.md#variation-br-5-no-behaviour-of-its-own), [Variation-BR-6](metamodel/Variation.md#variation-br-6-a-group-of-its-own-variants), [Variation-BR-7](metamodel/Variation.md#variation-br-7-its-form))
- An item says where it holds with `applies_in`, after `status`: the variation, linked, then its variants or groups in backticks, as a state follows its entity, e.g. ``- applies_in: [`Market`] `Fiscal` ``. The item holds in any of the values, and in the regions within them; `; ` separates two variations, and the item holds where both match ([Variation-BR-2](metamodel/Variation.md#variation-br-2-values-of-their-variation))
- An item without `applies_in` holds everywhere; an item with it is cited only where its path runs in its variants ([BR-27](rules/BR-27.md))
- An actor or a context says where it holds with `applies_in` too: an actor is one that the product deals with in its variants only, and takes part only where its path runs in them ([Actor-BR-3](metamodel/Actor.md#actor-br-3-only-where-the-product-deals-with-it)); a context is a part of the product that exists in its variants only, and its use cases hold within them ([Context-BR-11](metamodel/Context.md#context-br-11-its-use-cases-within-its-scope)); the scope is in the field, and the description does not repeat it ([Variation-BR-8](metamodel/Variation.md#variation-br-8-the-scope-in-its-field))
- An entity holds the variant of its instance in a field typed by the variation, e.g. ``market?: [`Market`]``; a value in a text is written after its variation, e.g. ``in [`Market`] `Austria` only``

## Settings

A setting is what an owner, a tenant, or a user chooses, such as a flag or the features of a plan, a field of an Entity or a ValueObject; where the product runs, such as a market, is a variant. A requirement, a business rule, a use case, or an extension that holds only under a setting says so in `applies_when`:

```markdown
## 3a. The venue lets no guest tip

1. System leaves the tip out

- applies_when: [`QRCode`].tips is `false`
- ending: back
- back_to: 4
```

- `applies_when` follows `status` and `applies_in`, and in an extension comes before its `ending`: one condition on a field, in the form of a condition in a use case, or a sub-bullet each for several, which all hold; two alternatives are two items ([SpecificationItem-BR-14](metamodel/SpecificationItem.md#specificationitem-br-14-scoped-by-a-setting))
- An item may have `applies_in` and `applies_when` both, and holds where both hold, e.g. in `Austria`, and while the QR code lets the guests tip
- The element of a condition is the one the behaviour runs in, e.g. the QR code that the guest scanned; a ModelElement has no `applies_when`, and a part of it that exists only under a setting says so in words
- The tool checks the form of each condition, its field, and its values, and notes a use case with no `applies_when` that cites an item with one; the overview lists, per field, what holds while it has each value

## Links

Every mention of an item is a link ([BR-8](rules/BR-8.md)), written in the reference style, so that the text stays readable:

- A TraceableItem is linked by its ID, e.g. `[R-PAY-1]`
- A LanguageItem is linked by its qualified ID in backticks, e.g. `` [`Bill`] ``, `` [`payments/Order`] ``
  - Markdown matches labels ignoring case: in a file that links a context, an element whose ID is the same but for case is linked by its qualified ID, e.g. `` [`payment/Payment`] `` next to `` [`payment`] `` ([BR-22](rules/BR-22.md)); any element may be linked by its qualified ID
- The definitions of the links are at the end of the file, one per label used in it, e.g. `[R-PAY-1]: ../../../normative/R-PAY-1.md`; the checker writes them, the checker, see [SKILL.md](SKILL.md#verify), and after an item is renamed or moved, it is run again ([BR-9](rules/BR-9.md), [BR-10](rules/BR-10.md))
  - The target is the file of the item and, for an item inside a file, the anchor of its heading, as GitHub makes it: lowercase, spaces turned into `-`, other punctuation such as the colon dropped, and a number added to a repeated anchor, e.g. `#uc-12-r1-lines-with-their-tips` for `### UC-12-R1: Lines with their tips`
  - An item with a file of its own, such as a goal, a requirement, or a use case, a context, and a step are linked without an anchor, e.g. `[G-1]: ../goals/G-1.md`
- A link is an upstream only in an `upstreams` field, or in the parentheses at the end of a step or of a path heading; anywhere else it is only for the reader. Naming a LanguageItem is never a link of the MetaModel
- A link to a page outside the specification, such as the `url` of an ExternalSpec, is written inline

## Scenarios

- A [Feature](metamodel/Feature.md) is a Gherkin `.feature` file, in `verification/` of the product for the Scenarios of ProductRequirements, or of the context of the use cases it verifies, a row of the index of its folder. Each Scenario is tagged with its ID, its status, and its upstreams, e.g. `@SC-7 @approved @UC-12-3a @R-PAY-4`, and an NFR Scenario also with `@nfr` ([Scenario-BR-1](metamodel/Scenario.md#scenario-br-1-its-tags))
- // TODO: how the file of a Feature is named; the example names it after the use case its Scenarios verify, e.g. `UC-12.feature`

```gherkin
@SC-7 @approved @UC-12-3a @R-PAY-4
Scenario: A declined payment can be retried
  Given a table guest is paying an open bill by card
  When the payment is declined
  Then the guest sees why, and can pay again
```

## Reviews

- A Review is a file in `verification/` of the product, e.g. `RV-1.md`, with the items it reviews as its upstreams, and the fields of [Review](metamodel/Review.md)

## Open questions

- A question that is not answered yet is a `// TODO` mark in the text of the item it concerns, e.g. `// TODO([ProductManagement]): which order type does a pickup order get for VAT?` ([BR-1](rules/BR-1.md))
- The mark names the Stakeholder who answers it, in parentheses after `TODO`, linked as any Stakeholder is; a question for someone outside, such as a vendor, is asked through a Stakeholder, e.g. `// TODO([ProductManagement]): ask the payment provider: can a payment be retried after a timeout?` ([BR-23](rules/BR-23.md))
- A proposed answer follows the question in the same mark, after `Proposed:`, e.g. `// TODO([ProductManagement]): does kitchen close also stop ordering in pickup mode? Proposed: yes, it stops pickup ordering too` ([BR-2](rules/BR-2.md))
- Once the question is decided, the answer is written into the specification, see [BR-3](rules/BR-3.md) and [the skill](guides/open-questions.md)

## Design

How the product works, apart from what it does, is `design/`, after the folders of the PRD ([Design](metamodel/Design.md)), and the PRD links nothing of it ([Design-BR-1](metamodel/Design.md#design-br-1-the-prd-links-no-design)). It holds the design system that the channels share, `ds/`, and `channels/`, a folder per channel, named by the ID of a Channel of kind `ui` ([ChannelDesign-BR-1](metamodel/ChannelDesign.md#channeldesign-br-1-named-by-its-channel)), with its own design system, `ds/`, and its interaction contexts, `ic/` ([UIDesign](metamodel/UIDesign.md)); each Channel says its `kind`, `ui`, `api`, or `cli`, and only `ui` has a design yet. In a workspace, the shared design system may be one of the [Library](#library), which the product names once, `- ds: <name>` in the body of `design/_index.md`, and the product then has no `ds/`, as the products of the example do with `shop` ([Design-BR-2](metamodel/Design.md#design-br-2-it-names-a-design-system-of-the-library-once)). See the [example](examples/shop/specs/products/ordering/design/_index.md).

```text
design/
  _index.md                 what it holds, `- ds: <name>` when it names a design system of the Library, and `## Contents`
  ds/                       the shared design system, unless the product names one of the Library
    _index.md               the foundations as its body, after the sentence of what it holds, and `## Contents`
    assets.css              optional: the fonts and the images of its components, embedded as data URIs, or a font linked where it is published, and the names of the icons
    tokens.resolver.json    the Tokens, with a profile per channel of kind `ui`
    tokens.css              written by the checker
    components.css          the styles of its components, by their tags, from the tokens only
    components.js           the custom elements of its components, a classic script
    components/
      _index.md             index of the Components
      PrimaryButton.md      a DesignComponent that the channels share
    .specshub/              written by the checker from the skill, and never read: anatomy.css and anatomy.js, the viewer that the pages link
  channels/
    _index.md               what it holds, and `## Contents`
    TableQR/
      _index.md             index: the navigation map, its design system, its interaction contexts, and the Shell
      index.html            written by the checker: the navigation map of the channel
      Shell.md              the Shell
      ds/                   the design system of the channel, optional
        _index.md           what it holds, and `## Contents`
        assets.css          optional, as in the shared one
        components.css      the styles of its components
        components.js       the custom elements of its components, which load after the shared ones
        components/
          _index.md         index of the Components
          BillLines.md      a DesignComponent of the channel
      ic/
        _index.md           index of the interaction contexts, each with its anatomy
        Bill.md             an InteractionContext
        Bill.html           written by the checker: its anatomy
```

- A DesignItem, a Shell, an InteractionContext, or a DesignComponent, is named by a PascalCase ID, linked by its qualified ID in backticks, its channel or `ds`, then `/` and its ID, e.g. `` [`TableQR/Bill`] ``, `` [`TableQR/BillLines`] ``, `` [`ds/PrimaryButton`] ``; the shell, the interaction contexts, and the components of a channel share its namespace, so the component of its frame is `Frame`; its upstreams are the Origins it comes from ([DesignItem](metamodel/DesignItem.md))
- A DesignComponent is in the design system of the one channel that draws it, or in the shared one when it is of a role that two or more channels have ([DesignComponent-BR-3](metamodel/DesignComponent.md#designcomponent-br-3-in-the-design-system-it-belongs-to)); it says what it is in its description, the first half of the tip of each part that places it, and its `tag`, the name of its custom element in backticks ([DesignComponent-BR-1](metamodel/DesignComponent.md#designcomponent-br-1-its-tag)), which starts with a short name of its channel, the same for all its components, e.g. `tqr-`, and with none for a shared one ([DesignComponent-BR-2](metamodel/DesignComponent.md#designcomponent-br-2-its-tag-names-its-channel)); `uses` names the components that its script draws inside it, such as a button that it places ([DesignComponent-BR-4](metamodel/DesignComponent.md#designcomponent-br-4-the-components-it-draws)):

  ```markdown
  # BillLines: Bill lines

  The lines of a bill, each article with its quantity, its price, and how many of its pieces are paid.

  - upstreams: [ProductManagement]
  - status: proposed
  - tag: `tqr-bill-lines`
  ```

- `components.css` of a design system selects its own components by their tags, and a shared one only inside them, and takes every colour and size from the tokens, `var(--…)` ([DesignSystem-BR-1](metamodel/DesignSystem.md#designsystem-br-1-styles-from-the-tokens)); `components.js` defines the custom element of each of its components, a classic script with no `import` or `export`, so that a page opened from a file loads it, and the scripts of a channel load after the shared one and may use what it defines ([DesignSystem-BR-2](metamodel/DesignSystem.md#designsystem-br-2-a-custom-element-per-component)); the tokens, in the shared design system only, are a resolver document of the Design Tokens Format, with a profile per channel, and the themes and the layouts that the shells name, see [Token](metamodel/Token.md); `assets.css` names the glyphs of an icon font, `--icon-<name>` with its code point, and a drawing or a script draws an icon by its name, `icon="plus"` ([DesignSystem-BR-4](metamodel/DesignSystem.md#designsystem-br-4-icons-by-their-names))
- The Shell says the layout and the navigation of its channel in its description, the component of its frame, and where the channel starts, a sub-bullet per interaction context, with `, when` and its condition ([Shell-BR-1](metamodel/Shell.md#shell-br-1-where-the-channel-starts)); with no `start` while that place is not designed, its description names it; `themes` names its themes, e.g. `light, dark`, and `layouts` its layouts by the kind of device or by a range of widths, e.g. `tablet, phone`, the first of each its default, contexts of the tokens ([Shell-BR-3](metamodel/Shell.md#shell-br-3-its-themes-and-its-layouts-are-in-the-tokens)); `components.css` arranges a component per layout by `[data-layout="phone"]`, so that an interaction context has one drawing, or several named ones:

  ```markdown
  # Shell

  One column on the guest's phone: the venue and the table at the top, the interaction context in the middle, and the button of the bill at the bottom.

  - upstreams: [ProductManagement]
  - status: proposed
  - component: [`TableQR/Frame`]
  - start:
    - [`TableQR/Menu`], when the guest scans the QR code on the table
  - themes: light, dark
  ```

- An InteractionContext, a file of `ic/` of its channel, has the steps of use cases done in it, `supports`, the interaction contexts it leads to, `leads_to`, then `## Drawing`, one `html` block of the custom elements of the design system of its channel and of the shared one, with example content, in the component of the shell ([Shell-BR-2](metamodel/Shell.md#shell-br-2-its-component-frames-each-interaction-context)), or, for a place that shows otherwise in some situations, a named drawing for each, two or more, a `###` with its name and its `html` block, the first the one its page opens at ([InteractionContext-BR-6](metamodel/InteractionContext.md#interactioncontext-br-6-one-drawing-or-several-named-ones)); its drawings show the text of the product as the product shows it; then `## Parts`, a Part per component that the drawings use, but the shell's: the component, what it does, its steps, and `; shows ` and the fields it shows ([InteractionContext](metamodel/InteractionContext.md), [Part](metamodel/Part.md)); it has no script of its own:

  ````markdown
  # Bill

  Where the guest reads the bill of the table, live from the POS, adds a tip, and pays what is outstanding.

  - upstreams: [ProductManagement]
  - status: proposed
  - supports: [UC-TAB-2-1], [UC-TAB-2-2], [UC-TAB-3-2], [UC-TAB-3-3]
  - leads_to: [`TableQR/Menu`]

  ## Drawing

  ### Open

  ```html
  <tqr-frame venue="Café Lumen" table="12">
    <tqr-bill-lines lines="Flat white | 2 | 6.80 | " total="6.80" paid="0.00" outstanding="6.80"></tqr-bill-lines>
    <primary-button label="Pay 6.80"></primary-button>
  </tqr-frame>
  ```

  ### Partly paid by another guest

  ```html
  <tqr-frame venue="Café Lumen" table="12">
    <tqr-bill-lines lines="Flat white | 2 | 6.80 | 1 of 2 paid" total="6.80" paid="3.40" outstanding="3.40"></tqr-bill-lines>
    <primary-button label="Pay 3.40"></primary-button>
  </tqr-frame>
  ```

  ## Parts

  - [`TableQR/BillLines`]: the bill of the table, read live from the POS, [UC-TAB-2-2]; shows [`BillLine`].(article, quantity, price, paid_pieces)
  - [`ds/PrimaryButton`]: pays the full outstanding amount, [UC-TAB-3-2]
  ````

- The checker writes `tokens.css` from the tokens ([DesignSystem-BR-3](metamodel/DesignSystem.md#designsystem-br-3-tokenscss-written-from-the-tokens)), the viewer of the anatomy from the skill, `design/ds/.specshub/anatomy.css` and `anatomy.js`, which it never reads, see [Overview](#overview), and in the folder of each channel, the anatomy of each interaction context, `ic/<ID>.html`, its drawing with each part named under the mouse, and a switch of the drawing, of the theme, and of the layout when it has several, a named drawing opened by its name after `#`, e.g. `Bill.html#Open`, and `index.html`, the navigation map; the pages open from a file, with no server, and load the shared design system, then the one of the channel, then the viewer, by relative paths ([UIDesign-BR-2](metamodel/UIDesign.md#uidesign-br-2-the-anatomy-written-from-the-files))
