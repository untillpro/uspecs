# Open questions

Help the person close the open questions of a specification. The [overview](../format/product.md#overview) lists them under "Open questions", by the Product, the Journeys, and each context, with their IDs, severities, and who answers each, and the decisions apart.

- Ask a question as an [open question](../glossary.md#open-question), an alert in the item whose text its answer would change, after the section it is about, its ID reserved by `uspecs.py reserve <product> Q`, with its owner, kind, severity, quote, and problem ([BR-1](../rules/BR-1.md), [BR-23](../rules/BR-23.md)); the quote is the words of the specification, verbatim, and the problem gives the evidence that [the glossary](../glossary.md#semantic-problem) asks for each kind, e.g. the readings of an ambiguity, a sub-list, or the situation in which both statements of a contradiction hold; what has none is no question
- Set its severity by how soon it is to be answered: `high`, first, when its answer may change much of the item, or other items; `medium`, next; `low`, last, a detail. Whatever it is, nothing is built from the item until the question is decided ([SpecificationItem-BR-12](../metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question)), so propose an answer that a person can take with a word, and never leave out a question so that its item can be built
- A question migrated from a `// TODO` of before 0.35 has the severity `medium`, and may have no quote or no problem, which the checker lists as `todo:`: give them when you work on its question, or read its item by [BR-32](../rules/BR-32.md); never by its words alone, with the item unread
- Propose answers one group at a time, in `proposed` of each question ([BR-2](../rules/BR-2.md)), the high ones first; tell the person which come from the specification or its source, which are your judgment, and which need someone outside, such as a vendor
- The person answers by ID, e.g. "Q-12 yes". Write each answer into the text of the item, turn its question into a decision, `[!NOTE]`, with `decided_by`, `decided_on`, and `decision` ([BR-3](../rules/BR-3.md)), run the checker, and name the questions in the commit. The answer may belong in another item than the one with the question: the decision moves there with it
- A question of an approved item that is implemented is answered from its code, and any question from a decision recorded elsewhere, without asking: a decision with `- decided_by: agent` and its sources under `derived_from` ([BR-3](../rules/BR-3.md)); tell the person which ones you decided so, and where the code differs from the proposed answer. When no source answers a question of an approved item, set the item back to `proposed`, and tell the person which
- "Confirm Q-12", of a decision of an agent: replace `agent` by the Stakeholder, and keep its sources
- Turn the answer into whatever fits it, e.g.:
  - "Q-3 yes", "Q-7 no: offer a tip at pickup too": change the item, its description, a step, or the fields of a model element, or add an item with `status: proposed`
  - "Q-10 does not matter": the decision says that the point is left open, and why, so that nobody asks it again
  - "Q-12 the venue decides": a setting in the model
  - "Q-15 not now": defer the item, or split off the part that waits as a deferred item; then defer what comes only from it, as the checker reports; the question stays open
  - "Q-7 never": reject the item, and decide the question
  - "no delivery at all": a ProductNonGoal, reject the items it rules out, and decide their questions
  - "Q-6 ask the payment provider": the question stays, and asks the payment provider through the Stakeholder who gets the answer, `**Q-6**: ask the payment provider: …`
  - "Q-1 no longer applies": delete the question, as nothing was decided
- Deciding a question does not approve its item; "approve BR-3" does ([BR-4](../rules/BR-4.md))
