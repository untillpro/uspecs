# Format: Hub

The specifications hub that holds the products: its root, its deliverables, the specifications of its software projects, and the Library. See the [format](../format.md) for the other parts.

## Root

A specifications hub is a collection of specifications, its products, the deliverables they run on, and the projects that build them ([SpecificationsHub](../metamodel/SpecificationsHub.md)); its root is the folder with `.specshub/`, which holds its specifications, the code repositories it works on, mounted in it, and the code of its own, if any, and a repository may hold several hubs. `uspecs.py` takes its root, checks `.specshub/`, then every specification it names, and prints the errors by their paths from the root. Before 0.24 the folder of a hub was `.uspecs/`, with `specshub.yml` in place of `hub.yml`, which the checker reads until `uspecs.py fix` moves it. See the [example](../examples/shop/README.md).

```text
<hub>/
  .specshub/
    hub.yml              the name of the hub, the version of the format, and the paths of the specifications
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

- `hub.yml` has `name`, the name of the hub, in kebab-case, once among the hubs of its repository, which names the counters of the IDs of its products and its rule sets, see [Reserve IDs](../SKILL.md#reserve-ids); `specshub`, the version of the format, for all the specifications of the hub, none of which names it again ([BR-29](../rules/BR-29.md)); and `products`, `deliverables`, and `projects`, each required, each a list of paths from the root of the hub, `[]` for none; a path is a specification, or a folder whose subfolders are specifications of that kind, for a product each with an `_index.md`; `repos`, the folder where the repositories are mounted, is `.repos` unless it says otherwise, and `index`, the name of the index of every folder, `_index.md` unless it names `README.md` ([BR-11](../rules/BR-11.md)) ([SpecificationsHub-BR-1](../metamodel/SpecificationsHub.md#specificationshub-br-1-specshub-holds-hubyml-and-reposyml-alone), [SpecificationsHub-BR-2](../metamodel/SpecificationsHub.md#specificationshub-br-2-each-path-names-specifications)):

  ```yaml
  name: ordering
  specshub: "0.38"
  products: [specs/products]
  deliverables: [specs/deliverables]
  projects: [specs/projects, specs/tools/linter]
  library: specs/library
  ```

- `repos.yml` lists the repositories, a name each, the folder it is mounted in, with its `url` and its `default_branch`; the root of a project under `.repos/` names one of them right under it ([SpecificationsHub-BR-3](../metamodel/SpecificationsHub.md#specificationshub-br-3-a-root-under-the-mounted-repositories-names-one)):

  ```yaml
  repos:
    - name: shop
      url: https://example.com/shop.git
      default_branch: main
  ```

- `uspecs.py mount <hub> [name...]` mounts the repositories: a bare clone of each in the profile, one per URL, which every hub and every checkout of the machine shares, `~/.local/share/uspecs/repos/<host>/<owner>/<repo>.git`, or under `$XDG_DATA_HOME` when it is set; the checkout of its default branch beside it, `<repo>/<default_branch>`, a worktree of the clone; and `.repos/<name>` a link to that checkout, a junction on Windows, a symbolic link elsewhere; a clone already in `.repos/<name>`, a folder of its own, is left as it is; a second run fetches and makes what is missing; with `--pull`, it moves each checkout of a default branch forward to `origin`, a fast-forward, when nothing in it is changed, as every hub of the machine reads it
- `uspecs.py branch <hub> <branch>` starts a change: a worktree of the repository of the hub on the branch, `<repo>/<branch>` in the profile, made from the checkout it is run in, with its repositories mounted, each linked to its default branch; `uspecs.py branch <hub> <branch> <repo>...`, run in that worktree, gives the repositories that the change touches a worktree on the branch, `<repo>/<branch>`, and points their links to it; the name of the branch is given, never chosen; a slash in it is a folder; a clone of its own is not branched
- `uspecs.py repos <hub>` lists the repositories, the hub's own first, `.`, how each is mounted, `link`, `branch <name>`, `clone`, or `not mounted`, and the projects in it; `uspecs.py repos <hub> <name>`, or `uspecs.py repos <hub> .`, the folders and files of that repository that no project covers
- The checks of a project that read its code, its paths and its scope, run when the code is there; a repository that is not mounted is a note
- Each level links the one under it alone: a product its deliverables, in its `deliverables.md`, a deliverable its projects, in `built_from` and `built_by`; a project links no deliverable and no product, a deliverable no product; the `quote` of an open question may link any of them, as it goes once the question is decided ([SpecificationsHub-BR-4](../metamodel/SpecificationsHub.md#specificationshub-br-4-each-level-links-the-one-under-it-alone))

## Deliverables

A deliverable is what is delivered and runs, or is installed, a file of `specs/deliverables/` ([Deliverable](../metamodel/Deliverable.md)); a product says what it runs on in `deliverables.md`, at its root ([ProductDeliverables](../metamodel/ProductDeliverables.md)), which no other file of the product links, but the `quote` of an open question ([ProductDeliverables-BR-2](../metamodel/ProductDeliverables.md#productdeliverables-br-2-the-prd-links-none-of-it)).

- A deliverable has its title, its ID, its description, and its bullets alone ([Deliverable-BR-1](../metamodel/Deliverable.md#deliverable-br-1-its-file-is-idmd-with-its-fields-alone)):

  ```markdown
  # order-server

  The server of ordering at the table: the API that the QR app of the guests calls.

  - kind: server_app
  - delivered: a Docker image, `shop/order-server`
  - built_from: [order-backend](../projects/order-backend/order-backend.md)
  - built_by: [order-devops](../projects/order-devops/order-devops.md)
  ```

- `deliverables.md` is `# Deliverables`, then `## Overview`, a section per concern with its flows, and `## Deliverables`, a line per deliverable, linked, then the channels of the product it provides, after `; channels:`, each channel provided by one at least ([ProductDeliverables-BR-3](../metamodel/ProductDeliverables.md#productdeliverables-br-3-each-channel-is-provided-by-a-deliverable)); a node of a flow is a deliverable, an actor, or an external system of the product, by its ID, or a node of the class `technology` ([ProductDeliverables-BR-1](../metamodel/ProductDeliverables.md#productdeliverables-br-1-each-node-of-a-flow-diagram-is-a-deliverable-an-actor-an-external-system-or-a-technology)):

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

A project specification is the index of a software project for whoever develops it, brief, see [ProjectSpecification](../metamodel/ProjectSpecification.md), [Architecture](../metamodel/Architecture.md), [Subsystem](../metamodel/Subsystem.md), [SubsystemComponent](../metamodel/SubsystemComponent.md), and [Issue](../metamodel/Issue.md):

```text
<project>/
  <project>.md           ProjectSpecification, with its Architecture, the root subsystem
  subsystems/
    payments.md          a Subsystem, with its components and its flows
  issues/
    I-1.md               an Issue
  code-rules/            its own CodeRuleSet, see Library
  spec-rules/            its own ProjectSpecRuleSet, see Library
```

- Its file is its ID, in kebab-case, its title too; its description says what it is for; its bullets are `root`, `stack`, `owner`, and `part_owners`, `read_at`, `docs`, `project_spec_rule_sets`, and `code_rule_sets` at most; then its sections, each optional but `## Components`, in this order: `## Scope`, `## Requires`, `## Commands`, `## Checks`, `## Components`, `## Subsystems`, `## Flows`, `## Issues`, `## Exposes`, `## Uses` ([ProjectSpecification-BR-1](../metamodel/ProjectSpecification.md#projectspecification-br-1-its-file-is-ididmd-with-its-fields-and-its-sections-alone))
- A component or a subsystem is a line, its name, its paths from the root of the project in backticks, and what it does; a subsystem is a file of `subsystems/`, with its components and its flows, and its line links it ([Subsystem-BR-9](../metamodel/Subsystem.md#subsystem-br-9-a-subsystem-is-a-file)); the name is unique in the project ([Subsystem-BR-10](../metamodel/Subsystem.md#subsystem-br-10-the-name-of-a-part-is-unique-in-its-project)); CI is a component of the project it builds and checks, and pipelines that release or deploy are a project of their own ([ProjectSpecification-BR-7](../metamodel/ProjectSpecification.md#projectspecification-br-7-its-ci-is-its-own)); the components and the subsystems cover every file of the scope in a folder, the files right at the root aside ([ProjectSpecification-BR-6](../metamodel/ProjectSpecification.md#projectspecification-br-6-its-components-cover-its-scope)); a use is a project of the hub, linked, or a system marked `(external)` ([ProjectSpecification-BR-4](../metamodel/ProjectSpecification.md#projectspecification-br-4-it-uses-projects-of-the-hub)):

  ````markdown
  # order-backend

  The backend of ordering at the table: it keeps the open tab of each table, sends its orders to the POS, and settles its bill.

  - root: `code/backend/`
  - stack: Go, net/http
  - owner: [library/OrderingTeam]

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

  - [I-1: A refused charge is retried forever](issues/I-1.md), [Payments](subsystems/payments.md)

  ## Uses

  - Payment provider (external): charges, and the webhooks of their results

  [library/OrderingTeam]: ../../library/origins/OrderingTeam.md
  ````

- `owner` is one link to a Stakeholder of the Library, who answers for the project ([ProjectSpecification-BR-8](../metamodel/ProjectSpecification.md#projectspecification-br-8-it-has-one-owner)); where others answer for some of its components or subsystems, `part_owners` has a sub-bullet per owner, with their `responsibility` and their `parts`, so that each part has exactly one owner, the nearest: who names it, else the owner of its subsystem, else the owner of the project ([ProjectSpecification-BR-9](../metamodel/ProjectSpecification.md#projectspecification-br-9-each-part-has-exactly-one-owner)). A part is linked by its name, or by `<subsystem>/<name>` when the file of a subsystem lists it; the checker writes the definitions at the end of the file ([ProjectSpecification-BR-10](../metamodel/ProjectSpecification.md#projectspecification-br-10-an-owner-of-parts-is-a-stakeholder-with-a-responsibility-and-a-part-at-least)):

  ```markdown
  - owner: [library/JaneDoe]
  - part_owners:
    - [library/JohnRoe]
      - responsibility: how a bill is paid and closed
      - parts: [Payments], [Tabs]
    - [library/PaymentsTeam]
      - responsibility: the amounts of a bill
      - parts: [payments/Bill]

  [library/JaneDoe]: ../../library/origins/JaneDoe.md
  [library/JohnRoe]: ../../library/origins/JohnRoe.md
  [Payments]: subsystems/payments.md
  [Tabs]: #components
  [library/PaymentsTeam]: ../../library/origins/PaymentsTeam.md
  [payments/Bill]: subsystems/payments.md#components
  ```

- An open question of a project is an alert as in a product, its `owner` the owner of the part it is about, else of the project, `- owner: [library/JaneDoe]`, and its ID of the series `Q` of the project, reserved by `uspecs.py reserve <project> Q` ([ProjectSpecification-BR-11](../metamodel/ProjectSpecification.md#projectspecification-br-11-an-open-question-names-an-owner-of-it))
- `## Checks` is what every change of the project passes before it is done, in order: a line each, the command in backticks, run from the root, and what it covers, then optionally ``; config `<file>` `` and ``; on `<pattern>`, ...``, the files that trigger it, in the syntax of the scope, any change of the project with none; a tool of `## Requires` that a check runs names its command after a comma, in backticks ([ProjectSpecification-BR-5](../metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass))
- `uspecs.py check-code <hub>` runs them, once a test names each Scenario that the hub newly flags ([Scenario-BR-9](../metamodel/Scenario.md#scenario-br-9-a-new-test-that-checks-it-names-it)): it takes the files changed in each repository since the default branch, with those not committed, maps each to its project by the scopes, finds the commands of `## Requires` on the PATH, and runs every check that a file changed triggers, from the root of its project, stopping at the first that fails; `--base <ref>`, or `USPECS_BASE`, in place of the default branch, e.g. `--base HEAD` for the changes not committed alone; `uspecs.py check-code <hub> <project>...` every check of the projects named, and nothing else
- A part whose code holds two or more parts with responsibilities of their own, that a developer needs to tell apart, is a subsystem, not a component; a component is one unit of code with one responsibility behind one entry point ([Subsystem-BR-7](../metamodel/Subsystem.md#subsystem-br-7-a-part-with-parts-of-its-own-is-a-subsystem))
- A file of a subsystem has its title, its description, `- path:`, and `## Components`, `## Subsystems`, and `## Flows` at most
- `## Flows` describes how the parts of a project or a subsystem interact. It opens with its interaction principle, one or two sentences that hold for every interaction between its parts, drawn or not, e.g. "Modules never call each other: a step calls an extension point, and the extensions declared on it run". A Mermaid `flowchart TD` follows, an arrow per interaction from the sender to the receiver, labelled by what is sent, and by how it is sent where that is not evident, e.g. `async`, `by QName`, `off the UI thread`. The diagram is representative, not exhaustive: it shows the interactions that a reader needs to find their way, and the code is authoritative for the rest; nothing may be inferred from the absence of an arrow, except what the principle states. A project or a subsystem with two parts or more, its components and its subsystems together, has `## Flows` ([Subsystem-BR-4](../metamodel/Subsystem.md#subsystem-br-4-parts-that-interact-have-flows)); its principle says what never happens too ([Subsystem-BR-5](../metamodel/Subsystem.md#subsystem-br-5-the-flows-state-their-principle)); each arrow is an interaction of the code, labelled by the name in the code of what is sent, a message, a command, an event, or data ([Subsystem-BR-6](../metamodel/Subsystem.md#subsystem-br-6-an-arrow-is-an-interaction-of-the-code)); a flow that crosses the border of a subsystem is drawn in its parent to the subsystem as one node, and in the subsystem to its part, the other end a neighbour ([Subsystem-BR-1](../metamodel/Subsystem.md#subsystem-br-1-a-flow-lives-in-the-smallest-subsystem-that-holds-both-its-ends)); a foundation part, with arrows to more than 4 other parts of the file and to more than a third of them, has a diagram of its own, `### <name>` under `## Flows`, which takes its arrows out of the main diagram, whose lead names it ([Subsystem-BR-8](../metamodel/Subsystem.md#subsystem-br-8-a-foundation-part-has-a-diagram-of-its-own)); every component and subsystem of the file is a node of one of its diagrams, every node has an arrow, and two nodes one arrow per direction at most ([Subsystem-BR-2](../metamodel/Subsystem.md#subsystem-br-2-its-nodes-are-defined-above-it))
- An issue is `issues/I-<n>.md`, its ID reserved by `uspecs.py reserve <project> I`, titled `# I-<n>: <what is wrong>`; under its title, an alert coloured by its severity holds its fields, `owner`, a Stakeholder of the Library, `severity`, `path`, `subsystem` at most, `consequence`, and `fix`; its details follow ([Issue-BR-1](../metamodel/Issue.md#issue-br-1-an-issue-is-titled-by-its-id-with-its-fields-in-an-alert))

## Library

The Library is what the products and the projects of a hub share, each taking what it names, at the folder that `library:` of `hub.yml` names, see [LibrarySpecification](../metamodel/LibrarySpecification.md), [RuleSet](../metamodel/RuleSet.md), and [AgentRule](../metamodel/AgentRule.md):

```text
specs/library/
  _index.md                 # Library, and what the hub shares
  product-spec-rules/
    <rule set>/             ProductSpecRuleSet, PSR-n
      _index.md             # Product specification rule set: <rule set>, and ## Rules, written by the checker
      <topic>.md            # <topic>, then ## Rules, and a ### heading per rule under it
  project-spec-rules/<rule set>/     ProjectSpecRuleSet, PJSR-n
  code-rules/<rule set>/             CodeRuleSet, CR-n
  design-systems/<name>/             the design systems that the products take, each as `design/ds/<name>/` of a product
  origins/                           Origin, what the design systems are read from, and who owns the projects, each `library/<ID>`, as `origins/` of a product has them
    _index.md                        # Origins, and a table of them, written by the checker
    <ID>.md                          # <ID>: <name>, its type, Stakeholder, TargetGroup, or ExternalSpec
```

- The rule set `default` of each kind holds for every product or project of that kind with nothing named, `product-spec-rules/default/` for every product, `project-spec-rules/default/` and `code-rules/default/` for every project, and is never named ([LibrarySpecification-BR-4](../metamodel/LibrarySpecification.md#libraryspecification-br-4-the-rule-set-default-holds-for-every-product-or-project-of-its-kind))
- A product names the rule sets it takes in `- product_spec_rule_sets:` of its `_index.md`, a project in `- project_spec_rule_sets:` and `- code_rule_sets:`, by their names, separated by commas, e.g. `- code_rule_sets: security, go`, each a rule set of its kind ([LibrarySpecification-BR-2](../metamodel/LibrarySpecification.md#libraryspecification-br-2-a-reference-names-a-rule-set-of-its-kind)); its own rules are a rule set in its folder, `spec-rules/` of a product or a project, and `code-rules/` of a project, its index titled by its kind and its ID, e.g. `# Code rule set: order-backend`
- A rule is a heading under `## Rules` of the file of its topic, its ID, a series per rule set, and its statement, then its explanation, then its bullets ([AgentRule-BR-1](../metamodel/AgentRule.md#agentrule-br-1-it-is-a--statement-its-explanation-and-its-bullets-status-when-violation-and-fix), [AgentRule-BR-2](../metamodel/AgentRule.md#agentrule-br-2-it-says-when-it-applies)):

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

- A design system of the Library, `design-systems/<name>/`, its class in `- type:` of its `_index.md`, e.g. `HTMLDesignSystem` ([BR-24](../rules/BR-24.md)), serves each product that takes it, listed in `- ds: <name>, <name>` of its `design/_index.md`, and each channel design of those products that names it, `- ds: <name>`, see [Design](design.md#design) and [ProductDesign-BR-2](../metamodel/ProductDesign.md#productdesign-br-2-ds-names-the-design-systems-of-the-library-that-it-takes); its tokens have a profile per UI channel that draws with it, of each such product, and the themes and the layouts it names, and it links no item of a product, its components with no upstreams of one ([InteractionDesignSystem-BR-1](../metamodel/InteractionDesignSystem.md#interactiondesignsystem-br-1-a-design-system-of-the-library-links-no-item-of-a-product)); the checker writes its `tokens.css` whole, the same for each product
- The origins of the Library, `origins/`, a file per Origin as in `origins/` of a product, are what its design systems are read from, and who owns the projects of the hub: a component of a design system links them as its upstreams by their IDs qualified by `library/`, e.g. `- upstreams:` with `[library/POS-CODE]`, and no origin of a product, and a project links its owners, `- owner: [library/OrderingTeam]`; each is loaded and checked with each product of the hub, and an ExternalSpec that no component of a design system of the Library names is an error ([LibrarySpecification-BR-5](../metamodel/LibrarySpecification.md#libraryspecification-br-5-its-origins-are-sources-and-owners), [InteractionDesignSystem-BR-1](../metamodel/InteractionDesignSystem.md#interactiondesignsystem-br-1-a-design-system-of-the-library-links-no-item-of-a-product))
- `uspecs.py rules <product or project>` prints the approved rules that hold for it, a line each, its own rule sets first; `uspecs.py rules <path> security/CR-1 ...` prints those rules in full, and an ID that does not hold, or is not approved, is an error
- `uspecs.py approve <rule set>` approves the proposed rules of a rule set once the person says they are agreed, those of the IDs alone when some are named, e.g. `approve <rule set> CR-1 CR-3`; `approve <project>` or `approve <library>` those of every rule set under the folder; a rule with an open question stays proposed, and an ID that names no rule, or the rules of two rule sets, is an error that approves nothing
- `uspecs.py reserve <rule set> CR` reserves the next number of a rule set, after the highest that its files hold, its counter keyed by the hub, e.g. `ordering/library/code-rules/security/CR`; the checker writes, for a hub, `## Rules` of the index of every rule set ([RuleSet-BR-1](../metamodel/RuleSet.md#ruleset-br-1-it-holds-its-index-and-a-file-per-topic-each-with-its-rules))
