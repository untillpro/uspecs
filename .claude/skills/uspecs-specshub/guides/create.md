# Create

The person may be a CEO: talk about the business, never about the MetaModel.

- Ask in plain words, one topic at a time. Never ask for IDs, types, fields or links: derive them
- Go through the topics in this order:
  1. Purpose, background and benchmarks
  2. Goals and non-goals: who wants the product, and what changes for them, see [Goals](goals.md)
  3. Roles and what each one needs; external systems; what happens at set times
  4. Channels
  5. Where the product behaves differently, such as in some markets, as Variations, with their variants and groups, see [Variation](../metamodel/Variation.md)
  6. Use cases: what each role wants to get done, as verb + object
  7. Contexts: propose them from the use cases and the data each one changes, and let the person confirm them; the value types that several of them use alike go in `model/` of the product, see [Model](../metamodel/Model.md); a group of its _index.md, or a subfolder, only when the person asks, see [Grouped](../metamodel/Grouped.md)
  8. The paths of each use case: the main success scenario, then what can go wrong but the fields and the rules of the model, and what differs in a variant
  9. Facts the product relies on, as Knowledge
  10. Business rules and requirements, those on the architecture and on the UI and UX included, each scoped to the variants where it holds, if not everywhere
- Write the files after each topic, run the checker, and show the result in the person's words, not as files; point them to `.overview.md` to read the whole
- Reserve the numbers of the new numbered items of a topic before writing them, see [Reserve IDs](../SKILL.md#reserve-ids)
- Give every _index.md a sentence right after its title that says what its folder holds ([BR-28](../rules/BR-28.md)): the checker writes it for a folder of a fixed type; write it for a subfolder, e.g. `normative/payment-provider/`, and replace the sentence of the skill when the folder holds more than it says
- Record where each item comes from: the Stakeholder, the TargetGroup, or the ExternalSpec it comes from is its upstream, see [Sources](sources.md)
- Put each requirement where [Requirement-BR-1](../metamodel/Requirement.md#requirement-br-1-a-requirement-of-one-use-case-alone-belongs-to-it) says
- What nobody knows yet, and every other [semantic problem](../glossary.md#semantic-problem) that the person does not settle at once, becomes an [open question](../glossary.md#open-question) ([BR-1](../rules/BR-1.md), [BR-23](../rules/BR-23.md)), when you see it, not at the end; a fact that nobody has confirmed is Knowledge with `status: proposed`
- Never invent a rule or a requirement. A new item is written `status: proposed`, unless the person says otherwise; point them to the proposed items in `.overview.md`
- Note what the MetaModel cannot express in `.coverage.md`, apart from the questions to the person, and the sources the person points to, see [Gaps of the model](gaps.md) and [Coverage](../format/product.md#coverage)
- End with the [review](review.md#review-what-was-written) of all that was written, and its report
