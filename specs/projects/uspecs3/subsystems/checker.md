# Checker

`uspecs.py` and its modules: it checks, fixes, and queries a specification or a hub, mounts and branches its repositories, runs the checks of its projects, lists what changed in their code since they were read, and the Scenarios that changed since they were flagged, reserves IDs, and checks the skill itself.

- path: `.claude/skills/uspecs-specshub/scripts/`

## Components

- CLI, `.claude/skills/uspecs-specshub/scripts/uspecs.py`, `.claude/skills/uspecs-specshub/scripts/_lib/__init__.py`, `.claude/skills/uspecs-specshub/scripts/_lib/check_specs.py`: a command each, `check` when none is named; `approve_items` approves under a path, the products and the rule sets of a hub that the path holds or is in, or one product, then the hub or the product is fixed and checked; `check_product` loads a `Prd` again after a fix, and `migrate_indexes` runs before anything is loaded
- Crashes, `.claude/skills/uspecs-specshub/scripts/_lib/crash.py`: `Crashes.at` guards each check of `check` and `fix`, so that one that crashes is kept, reported as an error, and the rest go on
- Markdown, `.claude/skills/uspecs-specshub/scripts/_lib/md.py`: `parse_doc`, a file into its headings, bullets, links, and link definitions, for every other part
- Model, `.claude/skills/uspecs-specshub/scripts/_lib/model.py`, `.claude/skills/uspecs-specshub/scripts/_lib/format.py`: the MetaModel read once, at import, `MODEL` and `Tracing`, and the format as constants, among them `MODEL_MAP` of `uspecs.py metamodel`
- Loading, `.claude/skills/uspecs-specshub/scripts/_lib/items.py`, `.claude/skills/uspecs-specshub/scripts/_lib/load_items.py`, `.claude/skills/uspecs-specshub/scripts/_lib/load_design.py`, `.claude/skills/uspecs-specshub/scripts/_lib/load.py`: the files of a product into `Item`, with its fields and upstreams, and `error`, which every layer above reports through
- Fix, `.claude/skills/uspecs-specshub/scripts/_lib/fix.py`: `resolve`, the item that a link names, for the layers above, and the link definitions and `## Contents` that `fix` writes
- Checks, `.claude/skills/uspecs-specshub/scripts/_lib/checks_model.py`, `.claude/skills/uspecs-specshub/scripts/_lib/checks_tables.py`, `.claude/skills/uspecs-specshub/scripts/_lib/checks_steps.py`, `.claude/skills/uspecs-specshub/scripts/_lib/checks_scopes.py`, `.claude/skills/uspecs-specshub/scripts/_lib/checks_glossary.py`, `.claude/skills/uspecs-specshub/scripts/_lib/checks.py`: the checks of the items of a product, a layer per concern, in that order, and `approve`
- Design, `.claude/skills/uspecs-specshub/scripts/_lib/design_tokens.py`, `.claude/skills/uspecs-specshub/scripts/_lib/design_pages.py`, `.claude/skills/uspecs-specshub/scripts/_lib/design_parts.py`, `.claude/skills/uspecs-specshub/scripts/_lib/design.py`, `.claude/skills/uspecs-specshub/scripts/anatomy/`: the checks of the design, and the files it writes, `tokens.css`, the bundles, and the anatomy pages, with the viewer of `anatomy/` written beside them
- Logic, `.claude/skills/uspecs-specshub/scripts/_lib/datalog.py`, `.claude/skills/uspecs-specshub/scripts/_lib/checks_logic.py`: the rules of the skill written in Datalog, in the `datalog` blocks of `metamodel/` and `rules/`, read once; `datalog.py`, the engine, which parses them, refuses an unsafe rule and a negation through a cycle, orders them in strata, and derives their facts to the fixpoint, by semi-naive evaluation; `checks_logic.py`, the facts of a product, as `## Facts` of TraceableItem defines them, and each `error` reported with its `why`
- Overview, `.claude/skills/uspecs-specshub/scripts/_lib/overview_sections.py`, `.claude/skills/uspecs-specshub/scripts/_lib/overview.py`: `.overview.md` of a product, written and checked, and the list of every file that the checker writes
- Specification, `.claude/skills/uspecs-specshub/scripts/_lib/prd.py`: `Prd`, the top of the stack, whose `check` runs every check of a product in its order
- Marks, `.claude/skills/uspecs-specshub/scripts/_lib/generated.py`: the files that the checker writes marked as generated in `.gitattributes`, as `git check-attr` reads them
- Workspace, `.claude/skills/uspecs-specshub/scripts/_lib/hub_file.py`, `.claude/skills/uspecs-specshub/scripts/_lib/workspace.py`: `.specshub/hub.yml` and `repos.yml`, or `.uspecs/specshub.yml` of a hub before 0.24 until it is migrated, parsed by a YAML reader of its own, and the checks across the specifications; in `hub_file.py`, what `hub.yml` says of one folder with no hub loaded: which folders are products, and the version of the format, which the parts under the Workspace ask too
- Projects, `.claude/skills/uspecs-specshub/scripts/_lib/project.py`, `.claude/skills/uspecs-specshub/scripts/_lib/owners.py`, `.claude/skills/uspecs-specshub/scripts/_lib/flows.py`: a project specification, its owners, in `owners.py`, its subsystems, issues, scope, and flows, the nodes and arrows of their diagrams and their foundation parts in `flows.py`, and `Reporter`, which the Workspace and the Library report through
- Deliverables, `.claude/skills/uspecs-specshub/scripts/_lib/deliverables.py`: the deliverables, and `deliverables.md` of each product, from the `ProductFacts` that the CLI gathers
- Library, `.claude/skills/uspecs-specshub/scripts/_lib/library.py`: the rule sets of the Library and the own ones, which takes which, `uspecs.py rules`, and `approve_rules`, the approval of the rules under a path
- Check code, `.claude/skills/uspecs-specshub/scripts/_lib/check_code.py`: `uspecs.py check-code`, the files changed mapped to the projects by their scopes, and their `## Checks` run
- Scenario tests, `.claude/skills/uspecs-specshub/scripts/_lib/scenario_tests.py`: the first part of `uspecs.py check-code`: the Scenarios flagged since the merge base, the `.feature` files changed read at both, and a test that names each, by `git grep` in the hub and in each of its repositories
- Drift, `.claude/skills/uspecs-specshub/scripts/_lib/drift.py`: `uspecs.py drift`, the components and subsystems of each project whose files changed since its `read_at`; transitional
- Stale, `.claude/skills/uspecs-specshub/scripts/_lib/stale.py`: `uspecs.py stale`, the flagged Scenarios of a product that changed since they were flagged, or whose path, requirement, or use case did, and the items that write their `progress` and changed since they wrote it, each version of a file read from git, by the commits of the branch, a merge as one
- Mount, `.claude/skills/uspecs-specshub/scripts/_lib/mount.py`: `uspecs.py mount` and `uspecs.py branch`, a bare clone per URL in the profile, worktrees, and the links of `.repos/`
- Migrate, `.claude/skills/uspecs-specshub/scripts/_lib/migrate.py`, `.claude/skills/uspecs-specshub/scripts/_lib/migrate_design.py`: the files of an older version of the format rewritten, before `fix` and `approve` load them: the folder of the viewer of each design system renamed to `.anatomy/`, then `.uspecs/` of a hub moved to `.specshub/`, by `git mv` where git tracks them
- Reserve, `.claude/skills/uspecs-specshub/scripts/_lib/reserve.py`: the next numbers of a series, in the ref `refs/uspecs/ids` of the remote, no branch, pushed with a lease, retried on a race; the counters of the branch `_uspecs-ids`, where they were before, taken over, and that branch closed
- Query, `.claude/skills/uspecs-specshub/scripts/_lib/query.py`, `.claude/skills/uspecs-specshub/scripts/_lib/query_model.py`: `uspecs.py index`, `find`, and `show`, and, in `query_model.py`, `uspecs.py metamodel`, which change nothing; `metamodel` prints a rule that the tool checks as its ID and its title, and a rule named by its ID in full, with its Datalog, the facts that it reads, and the predicates that it calls
- Skill, `.claude/skills/uspecs-specshub/scripts/_lib/skill.py`, `.claude/skills/uspecs-specshub/scripts/pyrightconfig.json`: `uspecs.py skill`, the rules of the skill against the rule IDs that the checks report, read from the code by `ast` and from the `error` of the Datalog, its Datalog checked, its links, and Pyright

## Flows

A product is one object, `Prd`, whose class stacks Loading, Fix, Checks, Design, Logic, Overview, and Specification, each a layer of mixins that calls the layers under it on the same object and never one above; a product never loads its hub, but reads its `hub.yml` for the version of the format and the Library, nor the hub a product: the CLI loads each, and hands the Workspace the `ProductFacts` of each product. No check prints: each reports an error that names its rule, and the CLI prints them, as Run and Mount print their own progress. The CLI is a foundation part, with a diagram of its own.

```mermaid
flowchart TD
  crashes["Crashes"]
  metamodel["MetaModel"]
  format["Format"]
  example["Example"]
  markdown["Markdown"]
  model["Model"]
  loading["Loading"]
  fix["Fix"]
  checks["Checks"]
  design["Design"]
  logic["Logic"]
  overview["Overview"]
  specification["Specification"]
  marks["Marks"]
  workspace["Workspace"]
  projects["Projects"]
  deliverables["Deliverables"]
  library["Library"]
  check_code["Check code"]
  scenario_tests["Scenario tests"]
  drift["Drift"]
  stale["Stale"]
  mount["Mount"]
  migrate["Migrate"]
  reserve["Reserve"]
  query["Query"]
  skill["Skill"]
  specs[("Specifications")]:::technology
  git[["git"]]:::technology
  pyright[["Pyright"]]:::technology
  specification -->|the checks, in order| checks
  specification -->|the check of the design| design
  specification -->|the rules in Datalog| logic
  logic -->|reads the datalog blocks| metamodel
  logic -->|the facts, from| checks
  specification -->|the check of .overview.md and its marks| overview
  specification -->|each check, guarded| crashes
  workspace -->|each load and check, guarded| crashes
  projects -->|each check, guarded| crashes
  markdown -->|reads the Markdown files| specs
  markdown -->|Doc, Section, Bullet| loading
  model -->|reads types, fields, rules| metamodel
  model -->|MODEL, Tracing| loading
  model -->|MODEL, FIELDS, ENUMS| checks
  loading -->|Item, Doc, ...| checks
  loading -->|the items of the design, Drawing| design
  fix -->|the item that a link names| checks
  fix -->|link definitions, ## Contents| specs
  design -->|the files of the design| overview
  design -->|tokens.css, bundles, anatomy pages| specs
  overview -->|.overview.md| specs
  overview -->|the files that the checker writes| marks
  marks -->|check-attr| git
  workspace -->|the folder of the Library| loading
  workspace -->|the version that the hub names| checks
  workspace -->|the products and the version of a hub| migrate
  workspace -->|the folder of each project| projects
  workspace -->|each deliverable, ProductFacts| deliverables
  workspace -->|the folder of the Library, each Taker| library
  deliverables -->|the lines of a flowchart| projects
  projects -->|ls-files| git
  library -->|## Rules of each index of a rule set| specs
  check_code -->|the files changed| projects
  check_code -->|diff --name-only| git
  scenario_tests -->|the base, the files changed since it| check_code
  scenario_tests -->|a version of a Feature| stale
  scenario_tests -->|show, grep| git
  drift -->|the parts and read_at of each project| projects
  drift -->|diff --name-only --relative| git
  stale -->|the flagged Scenarios, with their upstreams, the items that write their progress| specification
  stale -->|log --first-parent --follow, show| git
  mount -->|clone --bare, worktree add| git
  migrate -->|indexes renamed, links, versions, ...| specs
  reserve -->|refs/uspecs/ids, by fetch and push| git
  query -->|reads, for uspecs.py metamodel| format
  query -->|reads the elements| metamodel
  query -->|the rules in Datalog, for a rule in full| logic
  skill -->|reads the rule IDs of the checks, by ast| checks
  skill -->|the rule IDs of error, and the program checked| logic
  skill -->|reads, in the checks of the skill| example
  skill -->|_suppl/metamodel.md, the links of each README.md| metamodel
  skill -->|--outputjson, by uvx| pyright
  classDef technology fill:#C9E7B7,color:#333
```

### CLI

What the agent and the tests run: it parses the command, loads what it names, hands it to the part that does it, and prints what that part reports.

```mermaid
flowchart TD
  agent(["Agent"])
  tests["Tests"]
  cli["CLI"]
  crashes["Crashes"]
  specification["Specification"]
  workspace["Workspace"]
  library["Library"]
  check_code["Check code"]
  scenario_tests["Scenario tests"]
  drift["Drift"]
  stale["Stale"]
  mount["Mount"]
  migrate["Migrate"]
  reserve["Reserve"]
  query["Query"]
  skill["Skill"]
  agent -->|commands, a specification| cli
  tests -->|uspecs.py reserve, against bare remotes| cli
  cli -->|the folder of a product, Tracing| specification
  specification -->|errors, notes, todos| cli
  crashes -->|the crashes, by place| cli
  cli -->|ProductFacts| workspace
  cli -->|a Taker, IDs| library
  cli -->|the Workspace, --base| scenario_tests
  cli -->|the Workspace, the projects, --base| check_code
  cli -->|the Workspace, the projects| drift
  cli -->|a Prd| stale
  cli -->|the Workspace, the names, --pull| mount
  cli -->|the folders of the hub, SPECSHUB| migrate
  cli -->|the items, the series, the remote| reserve
  cli -->|a Prd, the words, IDs, ...| query
  cli -->|SKILL_DIR, --fix| skill
```
