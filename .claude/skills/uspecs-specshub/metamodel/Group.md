# Group

Items of a [Grouped](Grouped.md) under a header of its _index.md: `## Name: description`, a `###` within one, or a `####` within a `###`. Its items are files of the folder of its Grouped, as those in no group are; the header and the rows of its table are all that make it, and the checker writes the columns of the rows. It is generic, `Group<T>`, T the type of the items of its Grouped; it is neither a SpecificationItem nor traced.

## Fields

| Field               | Written | Meaning                                                                      |
| ------------------- | ------- | ---------------------------------------------------------------------------- |
| `name`              | heading | Before `: `, e.g. `POS`                                                      |
| `description`       | heading | After `: `, what the group holds, e.g. `what the product takes from the POS` |
| `items: T*`         | rows    | Its items, files of the folder of its Grouped, rows of its table             |
| `groups: Group<T>*` | section | The headers a level deeper within it: `###` within its `##`, `####` within its `###` |

## Rules

### Group-BR-1: Groups nest three levels deep at most

A group is a `##` header of the index, a `###` within one, or a `####` within a `###`, so that a large folder, e.g. of a thousand requirements, reads in three levels; no group is deeper, and a section that the checker writes, such as `## Ungrouped`, holds none.

- checked_by: tool
- violation: `##### Kitchen: the orders that reach the kitchen printers`, under `#### Orders`
- fix: its rows in `#### Orders`, or `#### Kitchen: …` as a group of its own

### Group-BR-2: A group says what it holds

The header of a group is its name, `: `, and what it holds, so that a reader, or an agent placing a new item, knows what belongs in it.

- checked_by: tool
- violation: `## POS`
- fix: `## POS: what the product takes from the POS, and writes back to it`

### Group-BR-3: Its path, its name in kebab-case, is unique among its siblings

A group is shown by its name as written, e.g. `POS`, and addressed by its path, its name in lowercase kebab-case, e.g. `pos`, the path it would have as a subfolder, as `normative/pos`; the paths of the groups of a folder, and of the groups within one group, are unique.

- checked_by: tool
- violation: `## Payment: …` and `## PAYMENT: …` in `normative/_index.md`, both `payment`
- fix: one group `## Payment: …` with the rows of both
