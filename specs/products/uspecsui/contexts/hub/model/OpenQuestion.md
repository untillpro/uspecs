# OpenQuestion: Open question

A question of an item, or of a term of the glossary, that is not answered yet, a mark in its text, as the format writes it, with who answers it.

- status: approved
- type: ValueObject
- fields:
  - who?: string(255), the Stakeholder who answers it, as the mark names it; none when it names none
  - question: text(2000)
  - proposed?: text(2000), the answer after `Proposed:`
