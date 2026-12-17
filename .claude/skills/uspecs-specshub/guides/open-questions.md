# Open questions

Help the person close the open questions of a specification. The [overview](../format/product.md#overview) lists them under "Open questions", by the Product, the Journeys, and each context, with who answers each.

- Mark a question with `// TODO([Stakeholder]): <kind>: question?` in the item it concerns, naming who answers it and its kind, `contradiction`, `ambiguity`, `vagueness`, or `gap` ([BR-1](../rules/BR-1.md), [BR-23](../rules/BR-23.md)); give its evidence in the question, as [the glossary](../glossary.md#semantic-problem) says for each kind, e.g. the two readings of an ambiguity, or the two statements of a contradiction, quoted, each with its item, and the situation in which both hold, in the form of [BR-23](../rules/BR-23.md); what has none is no question
- A mark with no kind is of before 0.32: give it its kind, and its evidence, when you work on its question, or read its item by [BR-32](../rules/BR-32.md); never by its words alone, with the item unread. The checker says how many are left
- Propose answers one group at a time, after `Proposed:` in the same mark ([BR-2](../rules/BR-2.md)); tell the person which come from the specification or its source, which are your judgment, and which need someone outside, such as a vendor
- The person answers by ID. Write each answer into the specification and delete the mark ([BR-3](../rules/BR-3.md)), run the checker, and name the questions in the commit. The answer may belong in another item than the one with the mark
- Turn the answer into whatever fits it, e.g.:
  - "BR-3 yes", "BR-7 no: offer a tip at pickup too": change the item, its description, a step, or the fields of a model element, or add an item with `status: proposed`; a reason that is not obvious goes into the body
  - "BR-10 does not matter": a sentence in the body says that the point is left open, and why, so that nobody asks it again
  - "BR-12 the venue decides": a setting in the model
  - "BR-15 not now": defer the item, or split off the part that waits as a deferred item; then defer what comes only from it, as the checker reports
  - "BR-7 never": reject the item
  - "no delivery at all": a ProductNonGoal, and reject the items it rules out
  - "R-PAY-6 ask the payment provider": the mark stays, and asks the payment provider through the Stakeholder who gets the answer, e.g. `// TODO([ProductManagement]): gap: ask the payment provider: …`
  - "R-ARCH-1 no longer applies": delete the mark
- Deciding a question does not approve its item; "approve BR-3" does ([BR-4](../rules/BR-4.md))
