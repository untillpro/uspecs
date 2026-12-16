---
name: uspecs-specshub
description: Edit and apply specifications written in SpecsHub, a typed language for the specifications of products and of the software projects that implement them -- typed items in a fixed folder format, which a checker verifies. Use it when someone wants to create, change, check, read, or apply the specification of a product or of a software project.
metadata:
  specshub: "0.31"
---

# SpecsHub

SpecsHub is a language for the specifications of products and of the software projects that implement them, designed for AI. Like a programming language, it has types and a fixed grammar that tools can check: every item follows the template of its type. It splits the business into contexts, each with its own precise vocabulary, so that AI builds the software and its tests from a specification with far less guesswork.

It has the types of a product: its goals, rules, requirements, use cases, scenarios, and design; and of the hub that holds products: the deliverables they run on, the software projects that build them, each with its components, checks, and rules, and the Library of what they share.

In short: SpecsHub is a typed language for the specifications of products and of the software projects that implement them; tools check it, and AI builds software and tests from it. A specification written in SpecsHub is a SpecsHub specification, or a specification for short.

Status: prototype. It has no tests and needs none; check a change by running the checker on the [example](examples/shop/README.md), a hub, and on the specifications it touches.

The skill writes version `specshub` of the specification format, in its frontmatter, and a specification names the version it is written in, in the frontmatter of its root `_index.md` ([BR-29](rules/BR-29.md)). A change to the format raises the version, and gets a line in [CHANGELOG.md](CHANGELOG.md), with what a specification has to do; then every specification is migrated, and gets the new version.

## What to read

Read what the task needs, when it needs it; never the whole skill first.

- For the task, its guide:
  - Write a specification with the person: [Create](guides/create.md)
  - Turn an existing PRD into one: [Transform](guides/transform.md)
  - Change one that exists: add or change items, or convert more of its sources: [Change](guides/change.md)
  - Work from several sources, or from a codebase: [Sources](guides/sources.md)
  - Check one: [Check](guides/check.md)
  - Close its open questions: [Open questions](guides/open-questions.md)
  - Meet what the MetaModel cannot express: [Gaps of the model](guides/gaps.md)
  - Design how a channel works, its interaction contexts, and its design systems: [Design](guides/design.md)
  - Answer a question from one: [Read](guides/read.md)
  - Write the specification of a software project, keep it current, or work in its code by it, its rules and its checks: [Project](guides/project.md)
- For a top-level word of SpecsHub, such as a specification, the MetaModel, a numbered item, or a series: the [glossary](glossary.md)
- For the kinds of item you write, what the [MetaModel](metamodel/README.md) and the [format](format.md) say of them, in one call, compact, and at its end the rules across the elements, each with when it applies; open a rule in `rules/` when it does:

  ```bash
  uv run {skill}/scripts/uspecs.py metamodel UseCase BusinessRule
  ```

  The kinds: ProductSpecification, Stakeholder, ExternalSpec, ProductGoal, ProductNonGoal, Role, RoleGroup, ExternalSystem, Channel, Variation, Context, ModelElement, UseCase, BusinessRule, ProductRequirement, AccessRule, Knowledge, Scenario, Feature, Review, Coverage, for `.coverage.md`, Glossary and Term, for `glossary.md`; for the design, ProductDesign, UIChannelDesign, HTMLDesignSystem, HTMLComponent, and HTMLInteractionContext, the concrete classes, with ChannelDesign and InteractionDesignSystem, which show their abstract bases; and for the hub, SpecificationsHub, Deliverable, ProductDeliverables, ProjectSpecification, Subsystem, Issue, LibrarySpecification, RuleSet, ProductSpecRule, ProjectSpecRule, and CodeRule
- For the map of a specification, every folder of items with its groups, each by its path, with its header and its count; then for the rows of a folder or of a group, one line per item, with its ID, type, status, file, and name, 100 a page, `--page 2` for the next; list the files of a folder so, never by a pattern of files, nor by reading its _index.md whole ([Grouped](metamodel/Grouped.md)):

  ```bash
  uv run {skill}/scripts/uspecs.py index <folder>
  uv run {skill}/scripts/uspecs.py index <folder> normative/pos
  ```

- For the items of a specification that a search matches, one line each, with its ID, name, file, and the line that matches:

  ```bash
  uv run {skill}/scripts/uspecs.py find <folder> "tax receipt"
  ```

- For items of a specification as they are written, each with what it links and what links it:

  ```bash
  uv run {skill}/scripts/uspecs.py show <folder> UC-1 BR-1
  ```

- For the shape of a finished specification, the files of the kind you write in the [example](examples/shop/specs/products/ordering/_index.md), a part of an ordering PRD 1.0: ordering on the open tab of a table and settling its bill, in two contexts and a Journey, with the payment methods of two markets as variants, and the design of its QR app, two interaction contexts on a design system

## Verify

Run the checker after every change, with [uv](https://docs.astral.sh/uv/); `{skill}` is the folder of this file:

```bash
uv run {skill}/scripts/uspecs.py fix <folder-of-the-specification>
```

- It first writes the link definitions at the end of every Markdown file, the `## Contents` and `## Items` of each _index.md that has them, and the sentence of the skill after the title of the _index.md of a folder of a fixed type that says nothing of what it holds, then the files of the [design](format/design.md#design) that it writes, `tokens.css`, the bundles of each design system from the parts of its components, `components.css` and `components.js`, and the pages of the anatomy, then the [overview](format/product.md#overview), `.overview.md`; without it, the checker only reports them when they are not up to date; what a rule, the docs, or a message call written *by the checker*, or *as the checker writes it*, this command writes, and this is the one place of the skill that names it
- `uspecs.py approve <path> [ID...]` first sets every proposed item with no `// TODO` under the path to `approved`, the path a hub, a product, a folder of one, a project, the Library, or a rule set, the rules of the rule sets under it too, or those of the IDs alone, e.g. `UC-3` or `security/CR-1`, then fixes the hub or the product that holds the path as the command above does; it approves a Scenario as any other item, in its tag; it keeps proposed, and says why, an item that references one it keeps, as [SpecificationItem-BR-13](metamodel/SpecificationItem.md#specificationitem-br-13-references-by-status) says, so a Scenario with its use case; what it approves with no VerificationCase downstream yet, the checker lists as a `todo:` ([BR-5](rules/BR-5.md)); an ID that names nothing under the path, or more than one thing, e.g. `CR-1` of two rule sets, is an error, and nothing is approved; run it only on what the person says is agreed, e.g. the rules of a rule set once they are reviewed, or a hub whose product is as a converted specification says
- Each line starts with `error:` or `todo:`, then the file and the line; an `error:` line then names the rule it breaks, with the prefix of the skill, e.g. `uspecs-specshub/ActionStep-BR-2`; `todo:` lines count the `// TODO` marks per item, then name what is approved and has no VerificationCase yet ([BR-5](rules/BR-5.md)), and are not errors
- An `error:` line that says `uspecs.py crashed here` is a fault of the checker, not of the specification: what it was checking there, and what depends on it, is not checked, the rest is, and the error of Python is on stderr; change nothing in the specification for it, and tell the person; one that says that a file is no text in UTF-8, or that the system refused something, says what to put right, outside the checker
- The exit code is 0 without errors, 1 with errors, and 2 when the folder cannot be read
- It checks the rules with `checked_by: tool`, and a part of those with `tool, partly`; the rest are yours, see [Check](guides/check.md)

After a change to the skill itself, run `uv run {skill}/scripts/uspecs.py skill --fix`. It checks that every rule has its ID, name, `checked_by`, violation, and fix; that every rule with `checked_by: tool` or `tool, partly` has a check in `uspecs.py`, and that every check of `uspecs.py` names a rule of the skill; that every relative link of its Markdown files, but those of `examples/`, names a file and a heading that exist; and it writes the index of the rules across the elements, in `rules/README.md`; the rules of an element are in its file. It also writes `_suppl/metamodel.md`, a page for people, which the agent does not read. It runs Pyright on `scripts/` with `uvx`, in the strict mode of `scripts/pyrightconfig.json`, and reports its errors and warnings, and a run that analyzes no file.

## Reserve IDs

Every new [numbered item](glossary.md#numbered-item), e.g. `G-6`, `UC-17`, or `R-POS-23`, takes its number from `uspecs.py reserve` of the checker before it is written, so that no two branches, and no two people, write the same ID ([SpecificationItem-BR-2](metamodel/SpecificationItem.md#specificationitem-br-2-a-unique-qualified-id)). Give it the [series](glossary.md#series), each followed by a count, 1 when omitted:

```bash
uv run {skill}/scripts/uspecs.py reserve <folder-of-the-specification> G UC 4
```

- It prints the IDs, one per line, in the order asked, here one G and four UCs, and reserves them all in one push, or none
- A requirement on the architecture takes the series `R-ARCH`, and one on the UI and UX `R-UX`, unless the person asks for others, though its source has an ID of its own, which stays in its `part`, see [Series](glossary.md#series), e.g. `uspecs.py reserve <folder> R-ARCH 2 R-UX 1`
- The numbers within an item need no reservation: a UCRequirement, e.g. `UC-12-R1`, an entity grant, e.g. `AR-1-1`, a channel grant, e.g. `Kiosk-CG-1`, a rule of an element, e.g. `Order-BR-2`, and the labels of steps and extensions
- The counters are files in the ref `refs/uspecs/ids` of the remote `origin`, or of `--remote`, which is no branch, so that GitHub does not list it, and a clone does not bring it; the first reservation takes them over from the branch `_uspecs-ids`, where they were before, and closes it, so that an older copy of the skill stops with an error at every counter that was there; it would still start a new series there, so update every copy; once no one has one, the person may delete that branch; one file per product specification or rule set and series, named by its key and the series: `<hub>/<product>/<series>`, e.g. `shop/ordering/UC`, by the name of the hub and the ID of the product, so that a folder moved or renamed keeps them; a rule set `<hub>/library/<kind>/<name>/<series>`, and an own one `<hub>/<product>/spec-rules/<series>` or `<hub>/project/<id>/<folder>/<series>`; a specification in no hub by its path in the repository, e.g. `products/ordering/UC`; each holds the last number reserved; the first number is the highest of the counter, of the counter under the path of the specification, which a keyed counter not written yet takes over, and of the numbers of the series in the checkout, plus one, so the IDs written already, by hand too, move it on
- A reserved number that no item takes leaves a gap, which is no error
- The exit code is 0 when it reserved them, 1 when it reserved none, e.g. when the remote cannot be reached or refuses the push, with what git said, and 2 when the folder holds no specification; then show the person the error, and write no new ID until a reservation succeeds

## Recognize a specification

A folder whose `_index.md` holds a ProductSpecification, next to the folders of the [format](format/product.md#files), such as `goals/`, `normative/` and `contexts/`.

## Deliver

Deliver a use case in slices: one or more of its paths, never spanning another use case.

## Flags

A Scenario says how far it is by a flag, the tag `@implemented` or `@verified` after its status, and how far a use case and a goal are follows from their Scenarios, so that a reader sees what is built with no scan of the code ([Scenario-BR-7](metamodel/Scenario.md#scenario-br-7-one-flag-once-it-is-approved)). The order is: the use case approved, its Scenarios written, and approved, or left proposed until they are implemented, then the code, then `@implemented`, and `@verified` later.

- A change that implements Scenarios ends with the step that flags them `@implemented`, as soon as its code is written and its checks pass, with no wait for a commit, a push, or a merge; one still proposed is approved by the same step, without asking, see [Project](guides/project.md#while-coding-in-it); `@verified` is set by quality assurance, never by the agent ([Scenario-BR-8](metamodel/Scenario.md#scenario-br-8-who-flags-it))
- `uspecs.py stale <path>`, of a product or a hub, lists the flagged Scenarios that changed since the commit that flagged them, or whose path, requirement, or use case did, with what changed: check each against the code, and take the flag off when the code does not do it; one that holds leaves the list once its flag is taken off and set again, in two commits. It reads the history of git, and changes nothing

## Writing

Write by the rules: one statement per item ([SpecificationItem-BR-10](metamodel/SpecificationItem.md#specificationitem-br-10-one-statement-per-item)), a short name and the statement as the description ([SpecificationItem-BR-6](metamodel/SpecificationItem.md#specificationitem-br-6-a-statement-has-a-name-and-a-description)), one sentence per step ([ActionStep-BR-1](metamodel/ActionStep.md#actionstep-br-1-one-actor-doing-one-thing)), the outcomes of every step that writes ([ActionStep-BR-10](metamodel/ActionStep.md#actionstep-br-10-its-outcomes-are-what-it-writes)), a behaviour stated once ([BR-7](rules/BR-7.md)), a rule about one element alone in the file of that element ([BusinessRule-BR-1](metamodel/BusinessRule.md#businessrule-br-1-at-product-level-or-in-its-element)), every field typed, with its limit ([Attribute-BR-2](metamodel/Attribute.md#attribute-br-2-its-type-first)), and the vocabulary of the LanguageItems, linked at every mention ([BR-8](rules/BR-8.md)).
