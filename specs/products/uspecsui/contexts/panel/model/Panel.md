# Panel

The panel under the editor, for the specification open: the tab it is open on, if any, and its filters.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - tab?: one of `OpenQuestions`, `Problems`, `Output`; none while it is closed
  - who?: string(255), the Stakeholder whose open questions it lists, as the marks name them; all, when none
  - questions_text: string(255), the filter of the open questions, over the question, the proposed answer, and the ID and the name of the item, or the name of the term and the word Glossary
  - problems_text: string(255), the filter of the problems
