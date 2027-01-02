# Idea

What somebody of the product team thinks of for a change, written down as it comes, before anybody has decided on it.

- status: approved
- type: ValueObject
- fields:
  - title: string(255), e.g. "A gift card as a present"
  - text?: text(10000), in the words of whoever had it, as long as they like; none when the title says it all
  - status: one of `Open`, `Closed`
  - closed_as?: string(255), what has become of it: a part of the change, a question, a follow-up, or dropped, with the reason, e.g. "follow-up: pictures on gift cards"; none while it is open

## Rules

### Idea-BR-1: The team has it, and closes it

The product team writes the ideas. The coding agent proposes what becomes of each, and closes it only as a person has decided; it never changes its title or its text.

- status: approved

### Idea-BR-2: None is open when a plan is implemented

No plan of a change is implemented while an idea of the change is open, as the idea may change the plan. One that comes later stops nothing, and is closed before the change is finished.

- status: approved
