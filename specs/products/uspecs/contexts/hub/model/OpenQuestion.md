# OpenQuestion: Open question

A question of an item, or of a term of the glossary, that is not answered yet, a mark in its text, as the format writes it, with who answers it and the kind of the semantic problem it asks about.

- status: approved
- type: ValueObject
- fields:
  - who?: string(255), the Stakeholder who answers it, as the mark names it; none when it names none
  - kind?: one of `Contradiction`, `Ambiguity`, `Vagueness`, `Gap`, the kind of its semantic problem, the word of the mark after who answers it; none when it has none, as in a product of before 0.32
  - question: text(2000)
  - proposed?: text(2000), the answer after `Proposed:`
