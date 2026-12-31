# Format: Product

The folders and files of a product specification, and the files beside its items: the overview that the checker writes, the coverage that the agent writes, and the glossary. See the [format](../format.md) for the other parts.

## Files

A product specification is a folder, its root `_index.md` the ProductSpecification; the name of the folder, in kebab-case and once among the products of the hub, is the ID of the product ([ProductSpecification-BR-1](../metamodel/ProductSpecification.md#productspecification-br-1-its-id-is-its-folder)). Every collection written `folder` in [the MetaModel](../metamodel/README.md), such as `goals` of the [ProductSpecification](../metamodel/ProductSpecification.md) and `uc` of a [Context](../metamodel/Context.md), is a folder, and every folder has an `_index.md`, its document, its index, so that a reader tells it from the `README.md` of a repository or of the code ([BR-11](../rules/BR-11.md)). A collection whose items are files of its folder is a [Grouped](../metamodel/Grouped.md): its _index.md lists each item once, and groups them, when the person asks, under headers, see [Groups](items.md#groups).

```text
<product>/
  _index.md              ProductSpecification; in no hub, after the frontmatter with the version of the format, `specshub`
  glossary.md            optional: the important terms that the model does not define, by context
  .overview.md           generated: the overview for readers
  .coverage.md           written by the agent: how far the specification covers its sources
  .proposals/            written by the agent: a file per proposal to improve the model, P-1-receipt.md
  origins/
    _index.md            index: the Stakeholders, the TargetGroups, and the ExternalSpecs, by group
    ProductManagement.md a Stakeholder, `- type: Stakeholder`
    OnlineShoppers.md    a TargetGroup, `- type: TargetGroup`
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
    _index.md            index: its .feature files, by group
    <feature>.feature    Scenarios of ProductRequirements
  design/                how the product works, apart from what it does, see Design below
  deliverables.md        optional, in a hub: what the product runs on, see Deliverables below
  spec-rules/            optional, in a hub: its own ProductSpecRuleSet, see Library below
    _index.md            contents
    ds/                  the design systems of the product, a folder each, <name>/: _index.md with its class, its tokens, styles, and scripts, and components/; and .anatomy/, generated: the viewer that the pages of the anatomy link
    channels/
      _index.md          the channels that have a design, in the groups of the channels, written by the checker
      TableQR/           the design of a channel, a UIChannelDesign: _index.md with its class, its design system, and where it starts, its navigation map, ds/, the extension of its design system, and ic/, its interaction contexts
```

- These are the only files and folders of a specification, and a folder that would be empty is left out ([BR-12](../rules/BR-12.md), [BR-20](../rules/BR-20.md))
- A product of a hub has no frontmatter, as its `hub.yml` names the version of the format for all its specifications ([Root](hub.md#root)). The root `_index.md` of a product that no hub names starts with frontmatter, the version of the specification format it is written in, the one in the frontmatter of the `SKILL.md` that writes it; no other file has frontmatter ([BR-29](../rules/BR-29.md)):

  ```markdown
  ---
  specshub: 0.38
  ---

  # Kiosk & QR Ordering Platform
  ```
- Each item of a collection has a file of its own, named by its ID, e.g. `G-1.md`, `UC-12.md`, or `TableGuest.md` ([BR-13](../rules/BR-13.md))
- The folders of the root follow the groups of [Tracing](../metamodel/TraceableItem.md#tracing): `goals/` for the Goals, `knowledge/` for the Knowledge, `normative/` for the Normative items at product level, and `verification/` for the VerificationCases at product level. They come in the order of Tracing, with the language of the product, `actors/`, `channels/`, `variations/`, and `model/`, before the Knowledge: where the items come from and what the product is for, then its terms, then the facts it relies on, its statements, its behaviour, and their verification; the glossary comes first of all, right after the overview, as a reader reads it first
- A folder of several types is one list, and the column Type of its `_index.md` tells them apart. The prefix of an ID tells its type, e.g. `G-` and `NG-` in `goals/`; an actor, an origin, and a ModelElement, whose IDs are names, say their type in `- type:`, e.g. `- type: Role` ([BR-24](../rules/BR-24.md))
- A folder of items groups them in its _index.md, see [Groups](items.md#groups), and may hold subfolders, each written as the folder itself, e.g. `normative/payment-provider/`, named in lowercase kebab-case, only when the person asks; a group comes first ([BR-25](../rules/BR-25.md)); the ID of an item depends neither on its group nor on its subfolder ([BR-26](../rules/BR-26.md))
- A folder has a short name, a word for what it holds, e.g. `goals`, `normative`, `uc`; the collections inside one item, such as `paths` and `steps`, are written in its file

## Overview

`.overview.md` is one page for readers, such as a CEO, who do not follow the files one by one. The checker writes it from the files, see [SKILL.md](../SKILL.md#verify), and the root `_index.md` links to it ([BR-18](../rules/BR-18.md)). Its name starts with a dot: the checker reads no dot-file ([BR-12](../rules/BR-12.md)), and a search with `rg` skips it, so that it finds each item in its own file only.

The other files that the checker writes for readers are in a folder `.anatomy/`, where they are needed, and the checker reads none of them either: the viewer of the pages of the anatomy, `anatomy.css` and `anatomy.js`, in `.anatomy/` of each design system that a UI channel draws with, of the product, `design/ds/<name>/.anatomy/`, or of the Library, see [Design](design.md#design).

It holds the sections below. Each item is linked, the heading of each section links to the file it comes from, the first section of a folder opens with the sentence of its index, which defines what the folder holds, e.g. "A channel is a medium that the product provides, …", and a table sorted by context has the context in its first column:

- The fields of the ProductSpecification
- The goals, each with its sub-goals under it, and the non-goals
- The actors, as `actors/` groups them: those in no group, then a subsection per group of its index, with what it holds, then per subfolder, in the order of its `## Contents`, with the sentence of its index; each with a table of its Roles, with who they are, their needs, their channels, and the use cases they are the primary actor of and act in, and a table of its external systems, with what they are, the channels they call, and the use cases where they serve the product, where Roles use them, and where they call the product; then a diagram of the Roles that specialize another Role, with that Role
- The channels, as a table of their IDs, descriptions, and the actors of their channel grants
- The variations, a table each: per variant, the variant it is within, its groups, the actors and the contexts scoped to it, when some are, the items scoped to it, and the extensions that name it, with those it gets from a group or from the variant it is within; then a table of its groups, with their variants, actors, contexts, items, and extensions
- The contexts, as a table of their responsibility and use cases; the context map, from what each context exposes, in two graphs, with no arrow for the elements of the product: the exposed entities, and the Conformist value types, the candidates for the model of the product ([Model-BR-5](../metamodel/Model.md#model-br-5-it-holds-the-types-that-several-contexts-use-and-none-defines)), each arrow labeled with the two elements that the downstream links in the most files, then `+N` for the rest, and the arrows of mutually dependent contexts in red where the arrow back is in the same graph, and everywhere when no graph has both; for each foundation context, one that more than 4 other contexts link, two diagrams of its own, one per graph, which take its arrows out of the two graphs; to review, the mutually dependent contexts, each direction with the elements it uses and the items that link them ([Context-BR-10](../metamodel/Context.md#context-br-10-a-mutual-dependency-of-two-contexts-is-kept-knowingly-or-dropped)); and the channels that the use cases of each context name
- The Journeys, as a table of their IDs, names, and the contexts their steps reach, in the order they reach them; then, to review, the use cases that no Journey names, and the channels of none of the use cases that Journeys name
- The state flow: for each state of an Entity, the use cases whose steps set it, as an outcome, or the rule that gives it, and the use cases whose precondition names it
- The use cases of each context, as a table of their context, primary actors, channels, goals, those that they name and those that their requirements reach, and status
- The business rules at product level, as a table of their sources, the items they apply at, and their status, without the rules of the elements; and the Knowledge, each fact assumed, confirmed, or refuted
- The domain model, as a table of the ModelElements, those of the product first, by subfolder and group, then those of each context, then by ID, with their type and definition
- The open questions: a table of every open question, sorted by where its item lives, the Product, the model of the product, the Journeys, then each context, then in the order of the items; with the item, its ID, its severity, the kind of its semantic problem, the Stakeholder who answers, the question, and its proposed answer, if any; then the decisions, with their item, ID, who decided, when, and the decision
- The approved items that rely on proposed Knowledge, as risks; then the deferred items, and the rejected items, without the rules of the elements

## Coverage

`.coverage.md` says how far the specification covers its sources: what they hold that it does not, and why, and what in the model blocks it or bends it. The agent writes it while it creates, transforms, or checks the specification, see [Gaps of the model](../guides/gaps.md), and `.proposals/` beside it, a file per proposal to improve the model, see [Proposals](#proposals); the checker reads no dot-file and never writes these ([BR-12](../rules/BR-12.md)), so they may hold `- [ ]` items, links, and free text.

```markdown
# Coverage of Kiosk & QR Ordering Platform

How far this specification covers its sources, as the agent notes it. The critical items block a faithful description; the proposals are an input to the next version of SpecsHub, the most important first. An item is checked once it is done, or dropped with a word why.

## Sources

- [PRD](origins/PRD.md) 1.0 of 2026-01-15: ordering on the open tab of a table, R-QR-2; checking and paying its bill, R-QR-8 to R-QR-13

## Critical

None.

## Proposals to improve the model

- [x] [P-1: What a receipt shows](.proposals/P-1-receipt.md) -- a document is the Entity it records, or a ValueObject, with the fields it shows: [`Receipt`](contexts/payment/model/Receipt.md)
  - Met in: before specshub 0.6, when the versions had no number
  - Closed in: specshub 0.6

## Left out

- [ ] §5, the system architecture, which is technical design

## Not converted yet

- [ ] Ordering at the kiosk, and ahead for pickup
```

The [example](../examples/shop/specs/products/ordering/.coverage.md) of the skill has one in full, with the file of its proposal.

- Its title is `Coverage of` and the name of the product; under it, the sentence that its critical items block a faithful description, and that its proposals are an input to the next version of SpecsHub, the most important first
- Its sections come in this order, each left out when it has no item, but `## Critical`, which then says `None.`, so that a reader sees that nothing blocks the specification:
  - `## Sources`: the sources that the specification is made from, see [Sources](../guides/sources.md), each with its version or commit, and the parts taken, cited by items or not; then a `- [ ]` per source found out of date, with what is out of date and where
  - `## Critical`: what the specification cannot say, not even in words, see [Two kinds](../guides/gaps.md#two-kinds): a `- [ ]` per gap, what was asked, then `Seen in`, `Rule`, by its qualified ID or none, `Met in`, `Lost`, what is left out or distorted, and `Change`, the change to the skill that would close it
  - `## Proposals to improve the model`: what the specification says in words, by a workaround, the open ones first, the most important first, then the checked ones, see [Rank the proposals](../guides/gaps.md#rank-the-proposals): a line per proposal, `- [ ]`, then its ID and its title, `P-<n>: <title>`, as a link to its file in `.proposals/`, then ` -- ` and why it stands there, with `Met in: specshub <version>` under it, and `Closed in: specshub <version>` once a version closes it; a gap checked before 0.27 is a line of its own, with no number and no file
  - `## Left out`: content of the sources that is not a PRD, such as technical design, an operational procedure, or a test hook of one environment, until it has another home
  - `## Not converted yet`: the parts of the sources that the specification does not hold yet
- Each item is a `- [ ]`, checked once it is done, or dropped with a word why; a checked item stays, as a record, until the person removes it, and a checked proposal keeps its file

### Proposals

A proposal is a file of `.proposals/`, beside `.coverage.md`: `P-<n>-<slug>.md`, numbered on from the highest that `.proposals/` or the lines of `## Proposals to improve the model` hold, and the slug a few words in kebab-case.

````markdown
# P-1: What a receipt shows

## Problem

What the receipt of a paid bill shows has no element that types it: its lines, its total, its tip, and its VAT.

- Seen in: R-QR-13, the hosted receipt and the emailed receipt
- Rule: none; a ModelElement has fields, not the sections and totals of a document
- Met in: before specshub 0.6, when the versions had no number
- Closed in: specshub 0.6

## Before

The workaround, as the specification had it: UC-TAB-3-R1 says where the receipt goes, not what it shows.

```markdown
### UC-TAB-3-R1: Receipt options

The receipt is on screen, as a QR code to a hosted receipt, and optionally by email.
```

## After

The items once the model changed, as the specification has them: the receipt is a ValueObject, which the last step of UC-TAB-3 shows; UC-TAB-3-R1 still says where it goes.

```markdown
7. System shows a confirmation and a [`Receipt`] ([UC-TAB-3-R1], [UC-TAB-3-R2])
```

```markdown
# Receipt

What a guest gets once a payment succeeds: on screen, as a hosted receipt behind a QR code, and by email.

- status: proposed
- type: ValueObject
- fields:
  - lines+: [`BillLine`], the lines of the [`Bill`] it pays
  - share?: [`Share`], the part of the bill that the guest pays, when it is one
  - total: decimal, 2 decimal places, computed by [Receipt-BR-1]
  - tip?: [`Tip`]
  - vat+: one per VAT rate of its lines, as the POS bill gives it
    - rate: decimal, 1 decimal place, a percentage
    - amount: decimal, 2 decimal places
```

## Change

A kind of ModelElement for a document, with its sections and its computed fields; closed otherwise in 0.6: a document is the Entity it records, or a ValueObject when it is not kept, with the fields it shows, see Model elements of `format/model.md`.
````

- Its title is its ID and the gap, in a few words
- `## Problem`: the gap, in a sentence, then `Seen in`, `Rule`, by its qualified ID or none, `Met in`, and `Closed in` once a version closes it
- `## Before`: the workaround, the items or their parts that it bends, as the specification has them, a `markdown` block each, with a line of what it loses when that is not plain
- `## After`: the same items once the model changes, as they would be written then, with any item the change adds; once closed, as the specification has them
- `## Change`: the change to the skill that would close it: an element, a field, or a rule, new or changed; once closed, what closed it, when that is not the change proposed

## Glossary

`glossary.md`, optional, beside the root `_index.md`, holds the important terms that the model does not define, for a reader who meets them in the prose or the sources ([Glossary](../metamodel/Glossary.md)): a `##` per section, `## Product` first, then a context each, by its ID, and a `###` per [Term](../metamodel/Term.md), which is no item. A term that a use case reads or writes is a ModelElement instead ([Term-BR-3](../metamodel/Term.md#term-br-3-it-is-neither-data-nor-the-steps-of-a-behaviour)). A term that a source defines in a glossary of its own, e.g. the terms of SpecsHub in the glossary of the skill, has as its entry the link of its heading there, alone, in a glossary of an ExternalSpec of the specification, whose `url` holds it, a folder of the same repository or a URL at a commit ([Term-BR-4](../metamodel/Term.md#term-br-4-a-term-of-an-external-glossary-links-its-heading-there-alone)). A glossary may take the glossary of an ExternalSpec whole: its title, its description, and the link of that `glossary.md` alone, with no anchor, under the `url` of the ExternalSpec, and no section or term of its own ([Glossary-BR-3](../metamodel/Glossary.md#glossary-br-3-a-glossary-that-takes-another-whole-holds-its-link-alone)):

```markdown
# Glossary

The important terms of the specification that its model does not define, taken whole from the glossary of an ExternalSpec.

[The glossary of uspecs-specshub](../../../.claude/skills/uspecs-specshub/glossary.md)
```

Otherwise it has its own sections and terms:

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

> [!WARNING]
> **Q-8**: what does the guest tap, and on which device?
> - owner: [ProductManagement]
> - kind: gap
> - severity: medium
> - quote: "Tap to Pay"
> - problem: no item says what the guest taps, a card or a phone, nor on which device, the terminal or the phone of the waiter
```

- An entry is the definition of the term, in a sentence or two, with where it comes from; the link of the item that the term names otherwise, alone; or an open question while the sources do not say
- An action is defined in a sentence with the link of its use case, never its steps
- Prose writes a term plainly, and may link its heading, `[order ahead](glossary.md#order-ahead)`; the checker checks that the heading exists, in the glossary taken when the glossary takes one whole
