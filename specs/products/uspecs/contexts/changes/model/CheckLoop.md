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

## Rules

### CheckLoop-BR-1: A correction starts the next round

When an agentic check or an agentic review leads to a correction, all its checks and reviews are `Open` again, and the next round starts with the tool checks; a finding that is answered, as it is wrong or not worth a change, starts none. In the next round the tool checks run on everything, while the agentic checks and the agentic reviews look at the corrections alone, and at what they can break elsewhere.

- status: approved

### CheckLoop-BR-2: At its cap a person decides

When the last round that the cap allows leads to a correction, the coding agent starts no other: it says what is still open, and asks the person how to go on. The same holds for the rounds of the tool checks of the hub, and of the agentic reviews of a pull request.

- status: approved

[`CheckResult`]: CheckResult.md
[`AgenticCheck`]: AgenticCheck.md
[`AgenticReview`]: AgenticReview.md
