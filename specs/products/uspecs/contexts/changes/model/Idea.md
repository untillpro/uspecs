# Idea

What somebody of the product team thinks of for a change, written down as it comes, before anybody has decided on it.

- status: approved
- type: ValueObject
- fields:
  - title: string(255), e.g. "A gift card as a present"
  - text?: text(10000), in the words of whoever had it, as long as they like; none when the title says it all
  - status: one of `Open`, `Closed`
  - closed_as?: string(255), what has become of it: a part of the change, a question, a follow-up, or dropped, with the reason, e.g. "follow-up: pictures on gift cards"; none while it is open
