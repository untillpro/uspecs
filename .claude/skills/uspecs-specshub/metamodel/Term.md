# Term

An important term of a specification that its model does not define, in its [Glossary](Glossary.md), unless the glossary takes the glossary of an ExternalSpec whole ([Glossary-BR-3](Glossary.md#glossary-br-3-a-glossary-that-takes-another-whole-holds-its-link-alone)): a `###` with the term, under the `##` of its section, and its entry, e.g. `### Online payment` with "Paying from the phone of the guest through the payment provider, not at the POS (PRD 1.0)." It is no item.

## Fields

| Field   | Written     | Meaning                                                                                                                                                                                                                                  |
| ------- | ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`  | heading     | The term as the product, its sources, or its people write it, e.g. `Tap to Pay`                                                                                                                                                         |
| `entry` | description | One of: its definition, in a sentence or two, with where it comes from, e.g. "(PRD 1.0)", or the items it is drawn from, e.g. "([R-ARCH-1])"; the link of the item that the term names otherwise, alone, e.g. `` [`Bill`] `` under `### Open bill`; the link of its heading in the glossary of an ExternalSpec, alone, e.g. `[Deliverable](../../../.claude/skills/uspecs-specshub/glossary.md#deliverable)` ([Term-BR-4](#term-br-4-a-term-of-an-external-glossary-links-its-heading-there-alone)); or an open question, after the heading, while the sources do not say what it means ([BR-23](../rules/BR-23.md)) |

## Rules

### Term-BR-1: It has an entry, once in its section

A term has an entry, and is once in its section; the same word may be a term in two sections, with a meaning in each, e.g. the split of a bill and the split of a card payment.

- checked_by: tool
- violation: `### Tap to Pay` with nothing under it; `### Open bill` twice under `## payment`
- fix: its definition, the link of its item, or an open question of the kind `gap`, "what does the guest tap, and on which device?"; one `### Open bill`

### Term-BR-2: It is not the name of an item of the model

A term is not the name of a LanguageItem, which the model defines; a word that names an item otherwise is a term whose entry is the link of that item.

- checked_by: tool
- violation: `### Bill`, where [`Bill`] is an Entity; `### Table QR`, the name of the channel `TableQR`
- fix: no term, as the item defines it; `### Check`, with `` [`Bill`] `` as its entry

### Term-BR-3: It is neither data nor the steps of a behaviour

A term that a use case reads or writes is data, a ModelElement, not a term ([BR-8](../rules/BR-8.md)); a term that names an action is defined in a sentence with the link of the use case that does it, never with its steps ([BR-7](../rules/BR-7.md)).

- checked_by: agent
- violation: `### Tip`, which a use case writes; `### Settle the bill`, with the steps of the payment
- fix: `Tip`, a ModelElement of its context; "Paying what is outstanding on the bill of the table ([UC-TAB-3])"

### Term-BR-4: A term of an external glossary links its heading there, alone

A term that a source outside the specification defines, in a glossary of its own, links the heading of that term there, alone, rather than restating it: the glossary of an ExternalSpec of the specification, `glossary.md` under its `url`, either a folder of the same repository, by a relative path from the root of the specification, and the link relative too, or a URL at its commit, of which the link is a part; a relative link names a heading that the glossary has, and a URL is checked by its prefix alone.

- checked_by: tool
- violation: `[Deliverable](https://github.com/example/specs/blob/main/glossary.md#deliverable)`, at no commit and of no ExternalSpec; `[Checker](../../../.claude/skills/uspecs-specshub/glossary.md#check)`, a heading that the glossary does not have
- fix: an ExternalSpec, e.g. `SPECSHUB` with `- url: ../../../.claude/skills/uspecs-specshub`, and the link under it; the heading as the glossary has it, `#checker`
