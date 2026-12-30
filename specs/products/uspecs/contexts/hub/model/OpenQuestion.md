# OpenQuestion: Open question

A question of an item, or of a term of the glossary, as the format writes it, an alert in its text, `> [!CAUTION]` or `> [!WARNING]`, with its ID, who answers it, the kind of the semantic problem it asks about, and its severity; once answered, a decision, `> [!NOTE]`, under the same ID, with who decided it, when, and what; or the mark of one in a specification of before 0.35, in the text that it asks about, which has no ID.

- status: approved
- type: ValueObject
- fields:
  - id?: string(20), its ID in the series `Q` of its product, e.g. `Q-12`; none for a mark of before 0.35
  - owner?: string(255), the Stakeholder who answers it, as it names them; none when it names none
  - kind?: one of `Contradiction`, `Ambiguity`, `Vagueness`, `Gap`, the kind of its semantic problem; none when it has none, as a mark of before 0.32
  - severity?: one of `High`, `Medium`, `Low`, its alert `[!CAUTION]` for high, `[!WARNING]` for medium and low; none for a mark
  - question: text(2000)
  - quotes*: text(2000), what the specification says that it asks about, each with where it is, an item or a step; two for a contradiction
  - problem?: text(2000), why it is a question
  - readings*: text(2000), the readings of an ambiguity, the items of the list under its problem, `…` last when more are possible
  - proposed?: text(2000), the answer that its author proposes
  - decided_by?: string(255), the Stakeholder who answered it, once it is a decision, or `agent`, when an agent took the answer from the sources, and nobody has confirmed it yet
  - derived_from*: text(2000), the sources of a decision, each a link, to an item or to a file at a commit; one at least when it is of `agent`
  - decided_on?: date, when it was answered
  - decision?: text(2000), the answer

A decision is no open question: it is counted, listed, and copied as none, and its item shows it where it is written.
