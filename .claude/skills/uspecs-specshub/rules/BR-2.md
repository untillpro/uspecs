# BR-2: A proposed answer is in the question

A proposed answer is the field `proposed` of its open question, its last, one answer, which whoever answers can take as it is.

- checked_by: agent
- when: proposing answers to open questions
- violation: the proposal in a second alert, in the text of the item, or in `problem`
- fix: `> - proposed: yes, it stops pickup ordering too`, the last field of the question
