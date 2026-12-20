# Grouped

Items of a type, in a folder: its items are files of the folder, its groups are headers of its _index.md, and its subfolders are Grouped of their own. It is generic, `Grouped<T>`, T the type of its items, e.g. `Grouped<Actor>`, or several, e.g. `Grouped<BusinessRule | ProductRequirement | AccessRule>`; it is neither a SpecificationItem nor traced. Every collection whose items are files of its folder is one, see the [ProductSpecification](ProductSpecification.md), the [Context](Context.md), the [HTMLDesignSystem](HTMLDesignSystem.md), and the [UIChannelDesign](UIChannelDesign.md), and it has no limit on the number of its items.

The checker keeps the groups and the place of each row, writes the columns of the rows, adds a new item to `## Items`, or to `## Ungrouped` once the folder has a group, switches the two when the first group comes or the last one goes, and removes the row of an item that is gone. Above 1000 items in a folder, it notes that the folder holds more files than the page of a folder of GitHub lists; the folder can grow on. An agent reads the index with `uspecs.py index`, never the index whole, see [What to read](../SKILL.md#what-to-read).

## Fields

| Field                     | Written | Meaning                                                                                                                        |
| ------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `name`                    | title   | The title of its index, e.g. `Rules and requirements`                                                                         |
| `description`             | title   | What it holds, the sentence after the title of its index                                                                      |
| `items: T*`               | files   | Its items in no group: files of the folder, named by their IDs, rows of `## Items`, or of `## Ungrouped` once it has a group   |
| `groups: Group<T>*`       | section | Its groups, `##` headers of its index, see [Group](Group.md)                                                                  |
| `subfolders: Grouped<T>*` | folder  | Its subfolders, each a Grouped with its own index, listed under `## Contents`, see [BR-25](../rules/BR-25.md)                 |

## Rules

### Grouped-BR-1: Each item is a row of its index, once

Every item of the folder is a row of its index, once: under `## Items`, or `## Ungrouped`, when it is in no group, or else in the table of one group; every row names an item of the folder; an item of a subfolder is a row of the index of the subfolder.

- checked_by: tool
- violation: the row of `BR-19` under `### Catalog` and under `### Orders`; a row of `BR-99`, which is no file of the folder
- fix: one row of `BR-19`; no row of `BR-99`; the checker writes the row of a new item under `## Ungrouped`

### Grouped-BR-2: A group or a subfolder is added only when the person asks

A Grouped starts with no group and no subfolder, all its items under `## Items`; add a group, or a subfolder, only when the person asks, then move into it the rows of the items it holds, and place each new item where it belongs. A group comes first: it costs a reader nothing, while a subfolder costs a read, and a pattern such as `normative/*.md` misses its items.

- checked_by: agent
- violation: groups added to `normative/_index.md` that the person did not ask for
- fix: the items under `## Items`, and the groups proposed to the person

### Grouped-BR-3: A folder holds groups or subfolders, not both

A folder holds groups or subfolders, not both, so that its children are of one kind, for a reader, for uspecsui, which shows a group as a folder, and for an agent placing an item; its items in no group stay possible either way, and a subfolder, a Grouped of its own, may hold groups. A folder that splits off one large group into a subfolder makes its other groups subfolders too.

- checked_by: tool
- violation: `## POS: …` in `normative/_index.md`, and `normative/adyen/`
- fix: `## Adyen: …` with the rows of its items, in place of `normative/adyen/`; or `normative/pos/` too, in place of `## POS: …`
