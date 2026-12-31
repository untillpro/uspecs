# Product

A specification in a folder of a hub, read into its model: in a specifications hub, a folder that `products:` of its `hub.yml` names, by its own path or by that of the folder over it, with an `_index.md`, a new one with nothing else too; in none, a folder whose `_index.md` is a Product of the format, next to one folder of its collections at least, such as `goals/` or `contexts/`.

- status: approved
- type: Entity
- identity: its name, within its hub
- owner: [`Hub`]
- fields:
  - name: string(255), the name of its folder, which the keys of its items begin with, e.g. `shop`
  - specshub?: string(20), the version of SpecsHub that it is written in, as the `hub.yml` of its hub names it, or, when no hub names the product, the frontmatter of its `_index.md`, e.g. `0.14`
  - items*: [`Item`]
  - groups*: [`Group`], its collections, its topics, and its Contexts
  - problems*: [`FormatError`]

[`Hub`]: Hub.md
[`Item`]: Item.md
[`Group`]: Group.md
[`FormatError`]: FormatError.md
