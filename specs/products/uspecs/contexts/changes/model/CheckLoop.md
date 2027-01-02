# CheckLoop: Check loop

The checks of a plan, of all the specifications that differ from the default branch, or of the code of one project, repeated until a round leads to no correction.

- status: approved
- type: ValueObject
- fields:
  - round: integer, the round that it is in, 1 at first, and again when it is started from outside, e.g. as a reviewer wants a change
  - round_cap: integer, 3 by default; a skill of the team can set another
  - tool_checks: [`CheckResult`]
  - agentic_checks*: [`AgenticCheck`]
  - agentic_reviews+: [`AgenticReview`], that of `skill:code-review` at least

[`CheckResult`]: CheckResult.md
[`AgenticCheck`]: AgenticCheck.md
[`AgenticReview`]: AgenticReview.md
