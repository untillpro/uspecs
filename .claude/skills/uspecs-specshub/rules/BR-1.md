# BR-1: An open question is a mark

A question that is not answered yet is a `// TODO` mark in the text of the item it concerns, e.g. "// TODO([ProductManagement]): gap: which order type does a pickup order get for VAT?", with who answers it and the kind of the [semantic problem](../glossary.md#semantic-problem) it asks about ([BR-23](BR-23.md)). What is no semantic problem is no open question.

- checked_by: agent
- when: writing what nobody knows yet
- violation: an open question in a separate list of questions, or in the commit message
- fix: a `// TODO` mark in the item it concerns
