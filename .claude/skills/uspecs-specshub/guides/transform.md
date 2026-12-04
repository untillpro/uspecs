# Transform

Turn an existing PRD into a specshub specification.

- Add the source as an ExternalSpec, e.g. `PRD` with its `version`, and give each item taken from it that upstream with the `part` it comes from, e.g. `part: R-POS-4`; with several sources, see [Sources](sources.md)
- An item of the result is `approved` when the source states it, and `proposed` otherwise, see [Sources](sources.md); once the open questions are answered, and the person says that the product is as its items say, `check.py --approve` approves the rest that it can, and says why it keeps the others, see [Verify](../SKILL.md#verify)
- Keep the IDs of the source where they fit the [prefixes](../model/TraceableItem.md#prefixes); write those items first, then reserve the numbers of the other numbered items, see [Reserve IDs](../SKILL.md#reserve-ids), which counts the IDs written already
- Put each requirement of the source where [Requirement-BR-1](../model/Requirement.md#requirement-br-1-where-a-requirement-goes) says, and keep its reference to the source, as [Requirement-BR-2](../model/Requirement.md#requirement-br-2-its-reference-to-the-source) says:
  - In the text of a step: the use case gets the upstream to the source, with the source IDs of all such requirements as `part`, e.g. `part: R-QR-9, R-QR-11`, since no arrow joins an Origin to a step
  - As a UCRequirement: an ID of that use case, e.g. `UC-12-R1`, and the source ID as `part`
  - As a ProductRequirement: it keeps its source ID
- Never keep a requirement at product level only because the source has it there
- Split what the model keeps apart, e.g. a step with several actors becomes several steps ([ActionStep-BR-1](../model/ActionStep.md#actionstep-br-1-one-actor-doing-one-thing))
- Turn what the source says per country, or per another variant, into a [Variation](../model/Variation.md) and the items scoped to its variants with `applies_in`: a list per country in one item becomes an item per variant, and a flag or a condition per country in the steps becomes an extension scoped to its variant, see [Variations](../format.md#variations)
- A term of the source: data that a use case reads or writes becomes a ModelElement ([BR-8](../rules/BR-8.md)); an important term that is not, such as a brand, a mode, or a document, an entry of the glossary, and a word that the source uses for an item, an entry with the link of the item; the glossary of the source, if any, is where to start, see [Glossary](../model/Glossary.md) and [Term](../model/Term.md)
- What the source leaves open about the product becomes a `// TODO` in the item it concerns ([BR-1](../rules/BR-1.md)); list these points for the person
- What the model cannot express is a gap of the model, not a `// TODO`: note it in `.coverage.md`, see [Gaps of the model](gaps.md)
- Note in `.coverage.md` the source, with its version or commit, what you left out as not a PRD, and the parts of the source that are not converted yet, see [Coverage](../format.md#coverage)
- When the person asks to keep the sections of the source, each becomes a group of the README.md of its folder, `## Name: description`, from what the section holds ([Group](../model/Group.md)); write the sentence of the README.md of each subfolder, from what it holds ([BR-28](../rules/BR-28.md))
