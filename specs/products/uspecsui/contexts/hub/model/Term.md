# Term: Term

A term of the glossary of a specification, under its section, with its entry, as the format writes it; it is no item.

- status: proposed
- type: ValueObject
- fields:
  - section: string(255), the `##` of the glossary that it is under, Product or the ID of a context
  - name: string(255), its `###`
  - entry: text(2000), its definition, the items it is drawn from, or the link of the item it names
  - todo?: [`OpenQuestion`], its open question, while the sources do not say what it means

[`OpenQuestion`]: OpenQuestion.md
