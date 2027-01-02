---
name: uspecs-specshub
description: Edit and apply specifications written in SpecsHub, a typed language for the specifications of products and of the software projects that implement them -- typed items in a fixed folder format, which a checker verifies. Use it when someone wants to create, change, check, read, or apply the specification of a product or of a software project, and always before changing, building, running, testing, debugging, or reviewing the code of a software project that has one, in specs/projects/, as its code rules and its commands are binding.
metadata:
  specshub: "0.38"
---

# SpecsHub

SpecsHub is a language for the specifications of products and of the software projects that implement them, designed for AI. Like a programming language, it has types and a fixed grammar that tools can check: every item follows the template of its type. It splits the business into contexts, each with its own precise vocabulary, so that AI builds the software and its tests from a specification with far less guesswork.

It has the types of a product: its goals, rules, requirements, use cases, scenarios, and design; and of the hub that holds products: the deliverables they run on, the software projects that build them, each with its components, checks, and rules, and the Library of what they share.

In short: SpecsHub is a typed language for the specifications of products and of the software projects that implement them; tools check it, and AI builds software and tests from it. A specification written in SpecsHub is a SpecsHub specification, or a specification for short.

Status: prototype. It has no tests and needs none; check a change by running the checker on the [example](examples/shop/README.md), a hub, and on the specifications it touches.

The skill writes version `specshub` of the specification format, in its frontmatter, and a specifications hub names the version that all its specifications are written in, once, in its `hub.yml`; a product that no hub names names it in the frontmatter of its root `_index.md` ([BR-29](rules/BR-29.md)). A change to the format raises the version, and gets a line in [CHANGELOG.md](CHANGELOG.md), with what a specification has to do; then every specification is migrated, and gets the new version.

## Start here

Find your work in this list, and read its guide before anything else; work of two kinds takes both guides, e.g. an update of the code that changes what the product does takes Code and Product.

- Something that a person wants to be different, small, by a prompt, or larger, as a change, with a folder of its own, to start, to discuss, or to go on with: [Change](guides/change.md)
- A change to implement, by a plan of its code: [Plan](guides/plan.md)
- A change, a pull request, or work of one's own to review: [Review](guides/review.md)
- The code of a project
  - Write, build, run, test, or debug it: [Code](guides/code.md); its code rules and its commands are binding
  - Write the specification of the project, or keep it current: [Project](guides/project.md)
- The specification of a product
  - Answer a question from it: [Read](guides/read.md)
  - Write a new one with the person: [Create](guides/create.md)
  - Make one from an existing PRD: [Transform](guides/transform.md)
  - Make one from several sources, or from a codebase: [Sources](guides/sources.md)
  - Add or change its items, or convert more of its sources: [Product](guides/product.md)
  - Write or review its goals: [Goals](guides/goals.md), with Create or Product
  - Design how a channel works, its interaction contexts, and its design systems: [Design](guides/design.md)
  - Check it: [Check](guides/check.md)
  - Close its open questions: [Open questions](guides/open-questions.md)
- Something asked that the MetaModel cannot express: [Gaps of the model](guides/gaps.md)
- This skill itself: the last paragraph of [Verify](#verify)

## What to read

Once the guide is read, look up what the task needs, when it needs it; never the whole skill first.

- For a top-level word of SpecsHub, such as a specification, the MetaModel, a numbered item, or a series: the [glossary](glossary.md); for what makes a specification impossible to build from, a contradiction, an ambiguity, a vagueness, or a gap, and what is none of them, its section [Semantic problems](glossary.md#semantic-problems)
- For the kinds of item you write, what the [MetaModel](metamodel/README.md) and the [format](format.md) say of them, in one call, compact, and at its end the rules across the elements, each with when it applies; open a rule in `rules/` when it does. A rule that the checker checks is its ID and its title there, which states it: write by the title, and let the checker catch the rest:

  ```bash
  uv run {skill}/scripts/uspecs.py metamodel UseCase BusinessRule
  ```

  The kinds: ProductSpecification, Stakeholder, TargetGroup, ExternalSpec, ProductGoal, ProductNonGoal, Role, RoleGroup, ExternalSystem, Channel, Variation, Context, ModelElement, UseCase, BusinessRule, ProductRequirement, AccessRule, Knowledge, Scenario, Feature, Coverage, for `.coverage.md`, Glossary and Term, for `glossary.md`; for the design, ProductDesign, UIChannelDesign, HTMLDesignSystem, HTMLComponent, and HTMLInteractionContext, the concrete classes, with ChannelDesign and InteractionDesignSystem, which show their abstract bases; and for the hub, SpecificationsHub, Deliverable, ProductDeliverables, ProjectSpecification, Subsystem, Issue, LibrarySpecification, RuleSet, ProductSpecRule, ProjectSpecRule, and CodeRule
- For a rule of the skill in full, to explain it, or to see why an item fails it: its words, its Datalog, the facts that it reads, and the predicates that it calls:

  ```bash
  uv run {skill}/scripts/uspecs.py metamodel TraceableItem-BR-4 BR-5
  ```

- For the map of a specification, every folder of items with its groups, each by its path, with its header and its count; then for the rows of a folder or of a group, one line per item, with its ID, type, status, file, and name, and of a component its `when`, 100 a page, `--page 2` for the next; list the files of a folder so, never by a pattern of files, nor by reading its _index.md whole ([Grouped](metamodel/Grouped.md)):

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
- `uspecs.py approve <path> [ID...]` first sets every proposed item with no open question under the path to `approved`, the path a hub, a product, a folder of one, a project, the Library, or a rule set, the rules of the rule sets under it too, or those of the IDs alone, e.g. `UC-3` or `security/CR-1`, then fixes the hub or the product that holds the path as the command above does; it approves a Scenario as any other item, in its tag; it keeps proposed, and says why, an item that references one it keeps, as [SpecificationItem-BR-13](metamodel/SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself) says, so a Scenario with its use case; what it approves with no VerificationCase downstream yet, the checker lists as a `todo:` ([BR-5](rules/BR-5.md)); an ID that names nothing under the path, or more than one thing, e.g. `CR-1` of two rule sets, is an error, and nothing is approved; run it only on what the person says is agreed, e.g. the rules of a rule set once they are reviewed, or a hub whose product is as a converted specification says
- Each line starts with `error:` or `todo:`, then the file and the line; an `error:` line then names the rule it breaks, with the prefix of the skill, e.g. `uspecs-specshub/ActionStep-BR-2`; `todo:` lines count the open questions per item, say which question has no quote or no problem yet ([BR-23](rules/BR-23.md)), or no VerificationCase yet ([BR-5](rules/BR-5.md)), and are not errors
- An `error:` line that says `uspecs.py crashed here` is a fault of the checker, not of the specification: what it was checking there, and what depends on it, is not checked, the rest is, and the error of Python is on stderr; change nothing in the specification for it, and tell the person; one that says that a file is no text in UTF-8, or that the system refused something, says what to put right, outside the checker
- The exit code is 0 without errors, 1 with errors, and 2 when the folder cannot be read
- It checks the rules with `checked_by: tool`, and a part of those with `tool, partly`; the rest are yours, see [Check](guides/check.md)

After a change to the skill itself, run `uv run {skill}/scripts/uspecs.py skill --fix`. It checks that every rule has its ID, name, `checked_by`, violation, and fix; that every rule with `checked_by: tool` or `tool, partly` has a check in `uspecs.py`, and that every check of `uspecs.py` names a rule of the skill; that every relative link of its Markdown files, but those of `examples/`, names a file and a heading that exist; and it writes the index of the rules across the elements, in `rules/README.md`; the rules of an element are in its file. It also writes `_suppl/metamodel.md`, a page for people, which the agent does not read. It runs Pyright on `scripts/` with `uvx`, in the strict mode of `scripts/pyrightconfig.json`, and reports its errors and warnings, and a run that analyzes no file.

## Reserve IDs

Every new [numbered item](glossary.md#numbered-item), e.g. `G-6`, `UC-17`, or `R-POS-23`, takes its number from `uspecs.py reserve` of the checker before it is written, so that no two branches, and no two people, write the same ID ([SpecificationItem-BR-2](metamodel/SpecificationItem.md#specificationitem-br-2-its-qualified-id-is-unique)). Give it the [series](glossary.md#series), each followed by a count, 1 when omitted:

```bash
uv run {skill}/scripts/uspecs.py reserve <folder-of-the-specification> G UC 4
```

- It prints the IDs, one per line, in the order asked, here one G and four UCs, and reserves them all in one push, or none
- A requirement on the architecture takes the series `R-ARCH`, and one on the UI and UX `R-UX`, unless the person asks for others, though its source has an ID of its own, which stays in its `part`, see [Series](glossary.md#series), e.g. `uspecs.py reserve <folder> R-ARCH 2 R-UX 1`
- The numbers within an item need no reservation: a UCRequirement, e.g. `UC-12-R1`, an entity grant, e.g. `AR-1-1`, a channel grant, e.g. `Kiosk-CG-1`, a rule of an element, e.g. `Order-BR-2`, and the labels of steps and extensions
- The counters are files in the ref `refs/uspecs/ids` of the remote `origin`, or of `--remote`, which is no branch, so that GitHub does not list it, and a clone does not bring it; the first reservation takes them over from the branch `_uspecs-ids`, where they were before, and closes it, so that an older copy of the skill stops with an error at every counter that was there; it would still start a new series there, so update every copy; once no one has one, the person may delete that branch; one file per product specification or rule set and series, named by its key and the series: `<hub>/<product>/<series>`, e.g. `shop/ordering/UC`, by the name of the hub and the ID of the product, so that a folder moved or renamed keeps them; a rule set `<hub>/library/<kind>/<name>/<series>`, and an own one `<hub>/<product>/spec-rules/<series>` or `<hub>/project/<id>/<folder>/<series>`; a specification in no hub by its path in the repository, e.g. `products/ordering/UC`; each holds the last number reserved; the first number is the highest of the counter, of the counter under the path of the specification, which a keyed counter not written yet takes over, and of the numbers of the series in the checkout, plus one, so the IDs written already, by hand too, move it on
- An [open question](glossary.md#open-question) of a product takes its ID the same way, of the series `Q`, e.g. `uspecs.py reserve <folder> Q 3`, though it is no item; those of a project, of the series `Q`, and its issues, of the series `I`, from the folder of the project, e.g. `uspecs.py reserve <project> Q I 2`
- A reserved number that no item takes leaves a gap, which is no error
- The exit code is 0 when it reserved them, 1 when it reserved none, e.g. when the remote cannot be reached or refuses the push, with what git said, and 2 when the folder holds no specification; then show the person the error, and write no new ID until a reservation succeeds

## Recognize a specification

A folder whose `_index.md` holds a ProductSpecification, next to the folders of the [format](format/product.md#files), such as `goals/`, `normative/` and `contexts/`. In a hub, `products:` of its `.specshub/hub.yml` names it, by its own path or by that of the folder that holds it ([SpecificationsHub-BR-2](metamodel/SpecificationsHub.md#specificationshub-br-2-each-path-names-specifications)); in no hub, the frontmatter of its `_index.md` names the version of the format, `specshub` ([BR-29](rules/BR-29.md)).

## Writing

Write by the rules: one statement per item ([SpecificationItem-BR-10](metamodel/SpecificationItem.md#specificationitem-br-10-one-statement-per-item)), a short name and the statement as the description ([SpecificationItem-BR-6](metamodel/SpecificationItem.md#specificationitem-br-6-a-statement-has-a-name-and-a-description)), one sentence per step ([ActionStep-BR-1](metamodel/ActionStep.md#actionstep-br-1-it-is-one-actor-doing-one-thing)), the outcomes of every step that writes ([ActionStep-BR-10](metamodel/ActionStep.md#actionstep-br-10-its-outcomes-are-what-it-writes)), a behaviour stated once ([BR-7](rules/BR-7.md)), no semantic problem, or an open question for it ([BR-32](rules/BR-32.md)), a rule about one element alone in the file of that element ([BusinessRule-BR-1](metamodel/BusinessRule.md#businessrule-br-1-a-rule-about-one-element-alone-is-in-its-file-any-other-at-product-level)), every field typed, with its limit ([Attribute-BR-2](metamodel/Attribute.md#attribute-br-2-its-type-starts-with-what-it-holds)), and the vocabulary of the LanguageItems, linked at every mention ([BR-8](rules/BR-8.md)).
