# Rules

The rules across the elements of the MetaModel, one per file. The rules of one element are in the file of that element, see [the MetaModel](../metamodel/README.md#rules), which also says how a rule is written. `checked_by` says who checks a rule: `tool`, `uspecs.py`; `agent`, by reading, in [Check](../guides/check.md); `when` says when to apply it. `uspecs.py skill --fix` writes this index.

## Rules

| ID                | Name                                                         | Checked by   | When                                                                                                                |
| ----------------- | ------------------------------------------------------------ | ------------ | ------------------------------------------------------------------------------------------------------------------- |
| [BR-1](BR-1.md)   | An open question is a mark                                   | agent        | writing what nobody knows yet                                                                                       |
| [BR-2](BR-2.md)   | A proposed answer is in the mark                             | agent        | proposing answers to open questions                                                                                 |
| [BR-3](BR-3.md)   | A decided answer is written in                               | agent        | writing an answer into the specification                                                                            |
| [BR-4](BR-4.md)   | Deciding is not approving                                    | agent        | writing an answer into the specification, or approving an item                                                      |
| [BR-5](BR-5.md)   | Approved items are covered                                   | tool         | approving an item, or adding Scenarios and Reviews                                                                  |
| [BR-6](BR-6.md)   | A Journey is not verified                                    | tool         | adding Scenarios and Reviews                                                                                        |
| [BR-7](BR-7.md)   | A behaviour is stated once                                   | agent        | writing steps, requirements, and business rules                                                                     |
| [BR-8](BR-8.md)   | The vocabulary                                               | agent        | writing any text of the specification                                                                               |
| [BR-9](BR-9.md)   | Every link resolves                                          | tool         | writing, renaming, or moving an item                                                                                |
| [BR-10](BR-10.md) | The link definitions are up to date                          | tool         | after every change, by the checker                                                                                  |
| [BR-11](BR-11.md) | An _index.md in every folder                                 | tool         | adding a folder                                                                                                     |
| [BR-12](BR-12.md) | Only the files and folders of the format                     | tool         | adding a file or a folder                                                                                           |
| [BR-13](BR-13.md) | A file per item, named by its ID                             | tool         | adding or renaming an item                                                                                          |
| [BR-14](BR-14.md) | One title per file                                           | tool         | writing any file                                                                                                    |
| [BR-15](BR-15.md) | The sections of an _index.md                                 | tool         | writing an _index.md                                                                                                |
| [BR-16](BR-16.md) | The sections of the file of an item                          | tool         | writing the file of an item                                                                                         |
| [BR-17](BR-17.md) | An _index.md lists what sits next to it                      | tool         | after every change, by the checker                                                                                  |
| [BR-18](BR-18.md) | The overview is up to date                                   | tool         | after every change, by the checker                                                                                  |
| [BR-19](BR-19.md) | The root _index.md holds the ProductSpecification            | tool         | writing the root _index.md                                                                                          |
| [BR-20](BR-20.md) | No empty folder                                              | agent        | adding or removing items                                                                                            |
| [BR-21](BR-21.md) | Several channels or Roles                                    | agent        | writing what holds for several channels or Roles                                                                    |
| [BR-22](BR-22.md) | Labels differ beyond case                                    | tool         | writing a link                                                                                                      |
| [BR-23](BR-23.md) | An open question says its kind and who answers it            | tool, partly | writing what nobody knows yet                                                                                       |
| [BR-24](BR-24.md) | A file says its type where its ID does not                   | tool         | adding an actor, an origin, a ModelElement, a channel design, or a design system                                    |
| [BR-25](BR-25.md) | A subfolder when the person asks, in lowercase kebab-case    | tool, partly | adding a subfolder                                                                                                  |
| [BR-26](BR-26.md) | An ID that depends neither on its group nor on its subfolder | agent        | adding an item to a group or a subfolder, or moving it                                                              |
| [BR-27](BR-27.md) | An item of a variant where it holds                          | tool         | citing a Normative item or a Knowledge item that holds in some variants only                                        |
| [BR-28](BR-28.md) | An _index.md says what it holds                              | tool, partly | writing an _index.md, or adding a subfolder                                                                         |
| [BR-29](BR-29.md) | The version of the format                                    | tool         | creating a specification, or after the skill changes the format                                                     |
| [BR-30](BR-30.md) | A file is split by topic before it grows large               | agent        | adding to a file of a hub                                                                                           |
| [BR-31](BR-31.md) | The files that the checker writes are marked as generated    | tool         | after every change, by the checker                                                                                  |
| [BR-32](BR-32.md) | A specification has no semantic problem                      | agent        | adding or changing an item, and once many are written, see [the review](../guides/check.md#review-what-was-written) |
