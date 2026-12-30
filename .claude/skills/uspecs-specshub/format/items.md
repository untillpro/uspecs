# Format: Items

How the index of a folder, the groups of a folder of items, and an item are written, with its fields and upstreams, and how items link each other. See the [format](../format.md) for the other parts.

## _index.md

The index of a folder is `_index.md`, or `README.md` in a hub whose `hub.yml` names it in `index:` ([BR-11](../rules/BR-11.md)). Every `_index.md` says what its folder holds, in a sentence right after its title ([BR-28](../rules/BR-28.md)), lists the files and folders next to it, so that a reader can go down from the root to every file ([BR-17](../rules/BR-17.md)), and holds only the sections below ([BR-15](../rules/BR-15.md), [BR-19](../rules/BR-19.md)). Its sections are named in words, capitalized, as the collections in the file of an item are. It takes one of two forms:

- **Content**: it holds items. The root holds the ProductSpecification, and a context folder its Context; their descriptions say what the folder holds
  - The `#` title of a context is its ID, the name of its folder, e.g. `# payments` ([Context-BR-1](../metamodel/Context.md#context-br-1-its-title-is-its-folder)); its ModelElements are files in its `model/` folder, see [Model elements](model.md#model-elements); after its `- status:`, `- exposes:` lists the elements that other contexts may link, e.g. `` - exposes: [`Location`], [`QRCode`] `` ([Context-BR-8](../metamodel/Context.md#context-br-8-it-links-of-another-context-only-what-that-context-exposes))
  - When files or folders sit next to it, such as the folders of the root, `model/`, `uc/`, and `verification/` of a context, or the subfolders of a folder of items, it lists them under `## Contents`, before its other `##` sections: one inline link each, labelled with the `#` title of its target, in the order of the tree above, then `: ` and the first sentence of what its target holds, e.g. `- [Channels](channels/_index.md): a channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API`. The checker writes this section
- **Index**: it lists every item of its folder exactly once
  - Its title, e.g. `# Channels`, then a sentence that says what the folder holds, then an optional body. For a folder of a fixed type, such as `actors/`, `variations/`, or `uc/`, the checker writes the sentence of the skill when there is none, e.g. "A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API."; it never overwrites one that is written, and replaces the sentence it wrote before, which said what the folder holds rather than defining it. A subfolder has no sentence of the skill: its author writes one, e.g. "The facts about the payment provider that the product relies on."
  - Its items in no group under `## Items` while it has no group, and `## Ungrouped` once it has one, after `## Contents`, if any; then its groups, see [Groups](#groups)
  - The folder of one type, `channels/`, `variations/`, `model/`, `knowledge/`, `journeys/`, and `uc/`: a table of items by ID, with their name and status, the primary actor of a use case, the type and definition of a ModelElement, and the variants and groups of a Variation
  - The folder of several types, `origins/`, `goals/`, `actors/`, `normative/`, and the `verification/` of the product: the same table, with a column Type, e.g. `Rule`, `Requirement`, `Access rule`; a `.feature` file is a row, its link and the name of its Feature, as in the `verification/` of a context
  - The checker writes these tables, in place of the sections per type that it wrote before
  - The `#` title of the index of a subfolder names it in words, e.g. `# Payment provider` ([BR-25](../rules/BR-25.md))
  - `contexts/`: one bullet per context, the link, then what the context is about, e.g. `` - [`payments`] Paying the bill of a table ``

## Groups

A folder of items, a [Grouped](../metamodel/Grouped.md), groups its items in its _index.md, when the person asks ([Grouped-BR-2](../metamodel/Grouped.md#grouped-br-2-a-group-or-a-subfolder-is-added-only-when-the-person-asks)): a group is a header, its name, `: `, and what it holds ([Group-BR-2](../metamodel/Group.md#group-br-2-a-group-says-what-it-holds)), a group within it a `###`, and a group within that a `####`, three levels at most ([Group-BR-1](../metamodel/Group.md#group-br-1-groups-nest-three-levels-deep-at-most)), each with the table of its items. The person places the row of each item, and the checker writes its columns: the index, not the file of the item, says its group.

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

- Every item is a row once: under `## Items` while the folder has no group, `## Ungrouped` once it has one, or in the table of one group ([Grouped-BR-1](../metamodel/Grouped.md#grouped-br-1-each-item-is-a-row-of-its-index-once)); the checker adds a new item to `## Items` or `## Ungrouped`, and the agent moves its row into the group it belongs to
- A group holds its table, and may hold a paragraph before it
- To move an item, move its row; its file and its ID stay ([BR-26](../rules/BR-26.md))
- An agent reads an index with `uspecs.py index`: every folder of items with its groups, then the rows of one folder or group, a page at a time, see [What to read](../SKILL.md#what-to-read); a folder may hold up to about 1000 items, the files that the page of a folder of GitHub lists, and the checker notes one that holds more
- A group is shown by its name, and addressed by its path, its name in lowercase kebab-case, e.g. `normative/pos` for `## POS: …`, unique among the groups of its folder ([Group-BR-3](../metamodel/Group.md#group-br-3-its-path-its-name-in-kebab-case-is-unique-among-its-siblings))
- A subfolder is a Grouped of its own, with its index and its groups, listed under `## Contents`; a group comes first, and a subfolder only when the person asks ([BR-25](../rules/BR-25.md)); a folder holds groups or subfolders, not both ([Grouped-BR-3](../metamodel/Grouped.md#grouped-br-3-a-folder-holds-groups-or-subfolders-not-both))

## Items

An item is a heading, an optional description, its fields, and an optional body; the file of an item holds nothing else ([BR-14](../rules/BR-14.md), [BR-16](../rules/BR-16.md)).

- **Heading**: its ID, then `: ` and its name when it has one, e.g. `# BR-3: One payment per bill`, `# KioskGuest: Kiosk guest`, `### UC-12-R1: Lines with their tips`, or the ID alone, e.g. `# Kiosk`, `# Bill` ([SpecificationItem-BR-4](../metamodel/SpecificationItem.md#specificationitem-br-4-the-title-of-an-item-is-its-id-and-its-name))
  - The `#` title of a file is the item it holds, e.g. `# BR-3: One payment per bill`, `# UC-12: Pay the bill`, `# payments`, or the name of the product
  - Only a heading takes the colon. A step that names a use case, a row of `## Items`, and an entry of `## Contents` write the link, then the name, e.g. `2. [UC-7] Place the order`, since a line that starts with `[UC-7]:` is a link definition
  - A collection field of an item in the same file, such as `requirements` of a use case or `rules` of a ModelElement, is a heading one level below the item, named after the field and capitalized, e.g. `## Requirements`, `## Rules`, with its items one level below it
  - A heading holds no formatting, and no links except the upstreams of a path, so its anchor stays plain
- **Description**: the first paragraph, right after the heading and before the fields: what the item is, in a sentence or two ([SpecificationItem-BR-5](../metamodel/SpecificationItem.md#specificationitem-br-5-the-description-comes-first)). The indexes and the overview show it where they describe an item, such as the definition of a ModelElement, or who an Actor is
  - A goal, a non-goal, a business rule, a requirement, or a Knowledge item is a statement, e.g. `# BR-3: One payment per bill`, then "A bill is paid only once." ([SpecificationItem-BR-6](../metamodel/SpecificationItem.md#specificationitem-br-6-a-statement-has-a-name-and-a-description))
- **Fields**: bullets after the description, `- field: value`, in the order of the tables of the MetaModel, the inherited `upstreams` and `status` first; every item writes its status, a Scenario as a tag, e.g. `@proposed` ([SpecificationItem-BR-11](../metamodel/SpecificationItem.md#specificationitem-br-11-the-status-is-written), [SpecificationItem-BR-7](../metamodel/SpecificationItem.md#specificationitem-br-7-a-field-is-one-bullet), [SpecificationItem-BR-8](../metamodel/SpecificationItem.md#specificationitem-br-8-it-has-only-the-fields-of-its-type-and-every-required-one), [SpecificationItem-BR-9](../metamodel/SpecificationItem.md#specificationitem-br-9-the-value-of-a-field-is-of-the-type-of-the-field))
  - A reference is a link, and a collection of references is a list of links separated by commas, e.g. `- channels: [`Kiosk`], [`TableQR`]`
  - An enum value is written bare, e.g. `- status: approved`
  - `applies_in` follows `status`, and on an actor or a context, their other fields: the variation, linked, then its variants or groups in backticks, e.g. ``- applies_in: [`Market`] `Germany`, `Austria` ``, see [Variations](model.md#variations)
  - `applies_when` follows `status` and `applies_in`, on a requirement, a business rule, a use case, or an extension: a condition on a field, or a sub-bullet each, which all hold, e.g. ``- applies_when: [`QRCode`].tips is `true` ``, see [Settings](model.md#settings)
- **Body**: free text after the fields, such as the reasons, the details, an example, or [open questions](../glossary.md#open-question) and decisions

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

The form of the `upstreams` field ([Upstream-BR-2](../metamodel/Upstream.md#upstream-br-2-upstreams-are-links-separated-by-commas-or-sub-bullets-with-their-fields)):

- `- upstreams:` lists the items upstream as links, e.g. `- upstreams: [G-1], [BR-3]`
- A `part` names one part of the document, or several, separated by commas, e.g. `part: R-QR-9, R-QR-10, R-QR-11` for the requirements that the steps of one use case state
- A `description` says why the link holds, only when that is not obvious, and always when the item serves two goals ([Upstream](../metamodel/Upstream.md))
- An upstream with a `part`, a `description`, or a `contradicts` is a sub-bullet, with its fields below it:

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

- A Normative item that departs from a source says so in `contradicts` of the upstream it departs from, an ExternalSpec, a sub-bullet per contradiction: what the source says, then, after `; `, why the item departs from it ([Upstream-BR-4](../metamodel/Upstream.md#upstream-br-4-a-contradiction-with-a-source-is-stated)):

```markdown
# R-12: A QR code expires

A QR code expires after 12 hours, and the guest can have it renewed once.

- upstreams:
  - [PRD]
    - part: R-QR-9, R-QR-10
    - contradicts:
      - R-QR-9 says 24 hours; no table is served for longer than 12
      - R-QR-10 says that a code is never renewed; a long dinner would lose its tab
  - [JaneDoe]
- status: approved
```

- A rule that is a decision table states what it decides, "as the table says", and has the table after its fields: a column per condition, headed by the field or the variation it tests and the element that holds it, e.g. `` `zone` of the [`Order`] ``, then a column per outcome, headed with `→`; a row per case, each cell a value in backticks, `-` for any value, or `not` before a value for any other; rows that overlap give the same outcome, and a bullet under the table says so, e.g.:

  | `zone` of the [`Order`] | `total` of the [`Order`] | → delivery fee |
  | ----------------------- | ------------------------ | -------------- |
  | `City`                  | 30 or more               | none           |
  | `City`                  | less than 30             | 3.00           |
  | not `City`              | -                        | 5.00           |

- A table may be read by its first row instead, the bullet "The first row that matches gives the outcome" under it: its rows in order, the first that matches decides, and they may overlap
- A rule that a field is `computed by` is checked by the tool when it is a decision table: its column `→` is that field, `` → `status` of the [`Bill`] ``, each cell a value of it; a condition is headed by a field of an element after the fields of its path, `` `lines.payment` of the [`Bill`] ``, and over a collection a cell starts with `all`, `any`, or `none`, then values joined by `or`; every case of the conditions matches a row, and where none does, a field that only its rule gives is an error, and a lifecycle that steps also move stays as it is, listed for the author to confirm ([Attribute-BR-3](../metamodel/Attribute.md#attribute-br-3-a-field-that-follows-from-others-names-the-rule-that-computes-it), [BusinessRule-BR-4](../metamodel/BusinessRule.md#businessrule-br-4-a-decision-table-that-computes-a-field-gives-it-in-its-column-)), e.g.:

  | `lines.payment` of the [`Bill`]  | → `status` of the [`Bill`] |
  | -------------------------------- | -------------------------- |
  | all `Paid`                       | `Paid`                     |
  | none `Paid` or `PartlyPaid`      | `Open`                     |
  | -                                | `PartlyPaid`               |

  - The first row that matches gives the outcome

- A formula is a code span, in the statement of a rule or in a cell of its table, e.g. `price * quantity - discount`; each name in it is defined in a bullet under it, as a field of a linked element or a value of a lookup, e.g. "`discount`: the discount of the [`Order`]", and an example with numbers from the source follows it, which a Scenario can take later
- A value of a lookup is the lookup, its key values in the order of its `key`, and a field, in a code span, e.g. `DeliveryFees(zone, size).fee`, each key value named under it as the names of a formula are ([Lookup](../metamodel/Lookup.md))
- An access rule, `normative/AR-1.md`, has `## Entity grants` after its fields, with an entity grant each, a `###` item: a description only for a nuance, then its status, its `actors`, its scope in `entities`, `all`, contexts, entity groups, Entities, or fields, as outcomes name them, what a broad scope leaves out in `except`, its `operations`, of `see`, `change`, `create`, and `delete`, and the condition under which it holds in `when`, in the form of a condition ([AccessRule](../metamodel/AccessRule.md), [EntityGrant](../metamodel/EntityGrant.md)), e.g.:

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

- A channel, `channels/Kiosk.md`, has `## Channel grants` after its fields, with a channel grant each, a `###` item `Kiosk-CG-1`: its status, its `actors`, who may use the channel, and, when only under a condition, its `when`; every channel has one at least, as a channel is used only by the actors of its channel grants, and a channel grant restricts no data ([ChannelGrant](../metamodel/ChannelGrant.md)), e.g.:

  ```markdown
  # KitchenScreen

  The screen of the kitchen, where the cooks prepare the orders.

  - status: approved

  ## Channel grants

  ### KitchenScreen-CG-1: Waiters with the permission

  - status: approved
  - actors: [`Waiter`]
  - when: [`staff/Waiter`].permissions has `UseKitchenScreen`
  ```

## Links

Every mention of an item is a link ([BR-8](../rules/BR-8.md)), written in the reference style, so that the text stays readable:

- A TraceableItem is linked by its ID, e.g. `[R-PAY-1]`
- A LanguageItem is linked by its qualified ID in backticks, e.g. `` [`Bill`] ``, `` [`payments/Order`] ``
  - Markdown matches labels ignoring case: in a file that links a context, an element whose ID is the same but for case is linked by its qualified ID, e.g. `` [`payment/Payment`] `` next to `` [`payment`] `` ([BR-22](../rules/BR-22.md)); any element may be linked by its qualified ID
- The definitions of the links are at the end of the file, one per label used in it, e.g. `[R-PAY-1]: ../../../normative/R-PAY-1.md`; the checker writes them, the checker, see [SKILL.md](../SKILL.md#verify), and after an item is renamed or moved, it is run again ([BR-9](../rules/BR-9.md), [BR-10](../rules/BR-10.md))
  - The target is the file of the item and, for an item inside a file, the anchor of its heading, as GitHub makes it: lowercase, spaces turned into `-`, other punctuation such as the colon dropped, and a number added to a repeated anchor, e.g. `#uc-12-r1-lines-with-their-tips` for `### UC-12-R1: Lines with their tips`
  - An item with a file of its own, such as a goal, a requirement, or a use case, a context, and a step are linked without an anchor, e.g. `[G-1]: ../goals/G-1.md`
- A link is an upstream only in an `upstreams` field, or in the parentheses at the end of a step or of a path heading; anywhere else it is only for the reader. Naming a LanguageItem is never a link of the MetaModel
- A part of a source, such as a requirement of a document, names its source by its link in its line, `[PAY-SPEC], AUTH-03` or `AUTH-03 of [PAY-SPEC]`, as `part` does in an upstream; an ID that is only an example is in backticks ([BR-8](../rules/BR-8.md))
- A link to a page outside the specification, such as the `url` of an ExternalSpec, is written inline
