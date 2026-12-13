# Panel

The panel under the editor, for the specification open: the tab it is open on, if any, and its filters, over the hub whole, whatever the tree shows.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - tab?: one of `OpenQuestions`, `Problems`, `Output`; none while it is closed
  - who?: string(255), the Stakeholder whose open questions it lists, as the marks name them, one name across the hub; all, when none
  - questions_text: string(255), the filter of the open questions, over the line as it shows, its specification and `›` first, the question, the proposed answer, and the ID and the name of the item, or the name of the term and the word Glossary; `shop › ` when a click on the count of the row `shop` wrote it
  - problems_text: string(255), the filter of the problems, over the line as it shows, its specification and `›` first, alike
