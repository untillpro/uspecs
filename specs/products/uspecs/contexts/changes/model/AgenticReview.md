# AgenticReview: Agentic review

What a skill of the coding agent, or a program of the repository, looks through for any problem, not against one named item as an agentic check does.

- status: approved
- type: ValueObject
- fields:
  - by?: string(255), the skill, e.g. `skill:code-review`, or the program, e.g. "Copilot", known once its review has come
  - apply?: text(1000), what to look at, and what for, e.g. "contradictions, gaps, and cases that nobody thought of"; none of a program
  - result: one of `Open`, `Done`: `Done` once each of its findings is corrected or answered and the last round led to no correction, and `Open` again once what was reviewed is changed
  - findings*: what it found; none of a program of the repository, whose findings are at the pull request
    - text: text(1000), e.g. "`shop:UC-4` does not say what happens when the card has expired"
    - result?: text(1000), how it was corrected, or the answer to it, none while it is open
  - summary?: string(255), e.g. "3 findings, 2 fixed, 1 answered"
