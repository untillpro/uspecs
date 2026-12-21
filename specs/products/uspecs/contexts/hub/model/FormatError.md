# FormatError: Format error

What uspecsui finds wrong in the files of a product, or in those of the hub beside its products, as `uspecs.py` reports it: a link, a place of the format, an ID; never a problem of what the specification means, which is an [`OpenQuestion`], nor of the code, which is an [`Issue`].

- status: approved
- type: ValueObject
- fields:
  - place: string(255), its file, from the folder of its specification, or of `hub.yml`, and its line, e.g. `_index.md:2`
  - rule: string(40), the rule of the format that it breaks, as `uspecs.py` names it, e.g. `BR-29` or `ActionStep-BR-2`
  - message: text(2000)
  - item?: [`Item`], the item that holds it, if any

[`OpenQuestion`]: OpenQuestion.md
[`Issue`]: Issue.md
[`Item`]: Item.md
