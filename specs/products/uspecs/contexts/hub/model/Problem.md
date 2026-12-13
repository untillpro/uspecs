# Problem

What uspecsui finds wrong in the files of a product, as `uspecs.py` reports it.

- status: approved
- type: ValueObject
- fields:
  - place: string(255), its file, relative to its product, and its line, e.g. `README.md:2`
  - rule: string(40), the rule of the format that it breaks, as `uspecs.py` names it, e.g. `BR-29` or `ActionStep-BR-2`
  - message: text(2000)
  - item?: [`Item`], the item that holds it, if any

[`Item`]: Item.md
