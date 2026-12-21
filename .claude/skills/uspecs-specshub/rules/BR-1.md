# BR-1: An open question is an alert in its item

A question that is not answered yet is an [open question](../glossary.md#open-question): a GitHub alert in the item whose text its answer would change, with its ID, who answers it, the kind of the [semantic problem](../glossary.md#semantic-problem) it asks about, and its evidence ([BR-23](BR-23.md)). What is no semantic problem is no open question.

It stands at the top level of the file, as GitHub draws no alert in a list: a question about a step stands after the steps of its path, one about a field after the fields of its item, one about a term after the text of its entry, and its quote names the step or the field. Its ID is reserved, `uspecs.py reserve <product> Q`, see [Reserve IDs](../SKILL.md#reserve-ids).

- checked_by: agent
- when: writing what nobody knows yet
- violation: an open question in a separate list of questions, or in the commit message; an alert in a list, which GitHub shows as a quote
- fix: an alert after the section of the item it concerns, `> [!WARNING]`, `> **Q-7**: which order type does a pickup order get for VAT?`, then its fields
