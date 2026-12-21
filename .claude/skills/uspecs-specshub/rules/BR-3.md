# BR-3: A decided answer is written in, and recorded

A decided answer is written into the text of the item, which then states it, and its open question becomes a [decision](../glossary.md#decision) under the same ID: a `[!NOTE]` with the question, `decided_by`, a Stakeholder, `decided_on`, the date, and `decision`, one line, with its reason where the text of the item does not give it; its kind, severity, quote, and problem go, as they were about the question. The decision stays in its item as the record of who decided and when; it never states the item again. One decision per question; a decision with no question before it gets no record. The checker checks its fields with those of the questions ([BR-23](BR-23.md)).

- checked_by: agent
- when: writing an answer into the specification
- violation: the alert of the question left as it was, with `Decided: TakeAway` in it; or the question deleted, and nobody can tell who decided
- fix: the item states that a pickup order is `TakeAway`, and the question is `> [!NOTE]`, `> **Q-7**: which order type does a pickup order get for VAT?`, `> - decided_by: [ProductManagement]`, `> - decided_on: 2026-12-21`, `> - decision: TakeAway, as it is taken away`
