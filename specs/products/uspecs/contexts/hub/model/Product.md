# Product

A specification in a folder of a hub, read into its model: a folder whose `_index.md` is a Product of the format, next to one folder of its collections at least, such as `goals/` or `contexts/`.

- status: approved
- type: Entity
- identity: its name, within its hub
- owner: [`Hub`]
- fields:
  - name: string(255), the name of its folder, which the keys of its items begin with, e.g. `shop`
  - specshub?: string(20), the version of SpecsHub that it is written in, as the frontmatter of its `README.md` names it, e.g. `0.14`
  - items*: [`Item`]
  - groups*: [`Group`], its collections, its topics, and its Contexts
  - problems*: [`FormatError`]

[`Hub`]: Hub.md
[`Item`]: Item.md
[`Group`]: Group.md
[`FormatError`]: FormatError.md
