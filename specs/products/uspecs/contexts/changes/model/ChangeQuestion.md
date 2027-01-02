# ChangeQuestion: Change question

A question of a change, on what it is or how it is done, with the solution that a person has decided, or that the coding agent proposes; not an [`hub/OpenQuestion`], which is written at an item of a specification.

- status: approved
- type: Entity
- identity: its number, within its change
- owner: [`Change`]
- fields:
  - number: integer, 1 or more, one more than the highest of its change, never used again
  - group?: string(255), a simple name under which questions of one topic stand together, e.g. "Payment"; none when there are few
  - question: text(1000), e.g. "Can a gift card pay a tip?"
  - solution: what the coding agent proposes while it is open, and what a person has decided once it is answered
    - answer: text(1000), e.g. "no, only the bill"
    - gain: string(255), the one that decides, in about ten words, e.g. "simple to build and to explain"
    - cost: string(255), the same, e.g. "the guest pays the tip another way"
  - alternatives+: what else it could be, or could have been
    - answer: text(1000), e.g. "yes, a tip too"
    - gain: string(255), e.g. "one payment for all"
    - cost: string(255), e.g. "the tip has to be paid out to the waiter"
  - examples*: string(2000), the path of a file or a folder in `examples/` of the change, by which the coding agent shows what it asks or proposes, e.g. `examples/1-bill-with-gift-card.md`
  - status: [`ChangeQuestionStatus`]
- transitions of status:
  - Open -> Answered: a person accepts its solution, or an alternative, which changes places with it
  - Answered -> Open: a person wants to decide it again

## Rules

### ChangeQuestion-BR-1: A person answers it

Only a person makes a question `Answered`; the coding agent proposes, and writes down what the person has decided.

- status: approved

### ChangeQuestion-BR-2: It is always written down

A question about the change, what it is or how it is done, is written to the questions of the change before the coding agent asks it, never asked in a conversation alone, where it is lost once the conversation goes on; and its answer is written there as soon as it is given.

- status: approved

### ChangeQuestion-BR-3: It shows a choice, with gains and costs

A question has a solution and one alternative at least, each with its gain and its cost, so that a person can decide without asking back, and one sees later why it was decided so. When a person takes an alternative, it becomes the solution, and the solution an alternative; when they have an answer of their own, it becomes the solution, and what was proposed an alternative.

- status: approved

[`hub/OpenQuestion`]: ../../hub/model/OpenQuestion.md
[`Change`]: Change.md
[`ChangeQuestionStatus`]: ChangeQuestionStatus.md
