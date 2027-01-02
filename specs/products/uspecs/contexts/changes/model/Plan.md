# Plan

What a change does to the code of the projects of one hub, by the specifications that it has updated there: how that code is changed and checked, and how all of it is merged, the specifications too.

- status: approved
- type: Entity
- identity: its name, within its change
- owner: [`Change`]
- fields:
  - name: string(255), e.g. "Pay the bill by gift card"
  - hub: [`hub/Hub`]
  - check_loop: [`CheckLoop`], of the plan itself, with no agentic checks
  - specification_check_loop?: [`CheckLoop`], of all the specifications that differ from the default branch, together, before the code; none when none does
  - specifications_committed?: bool, true once what that loop corrected is committed and pushed, and false again when it corrects something; none when no specification differs
  - code_changes*: [`CodeChange`]
  - implemented_scenarios*: the Scenarios that it implements
    - id: string(255), its product and its qualified ID, e.g. `shop:SC-26`
    - name: string(255), e.g. "The guest pays by gift card"
    - done: bool, true once its code and its tests are written, the coding agent has compared them with what the Scenario and its use case say, and it is flagged `@implemented`
  - scenarios_committed: bool, true once the flags of its implemented Scenarios are committed and pushed, and false again when one of them is changed
  - tool_checks: [`CheckResult`], of the hub as a whole
  - round: integer, the round of its tool checks, 1 at first
  - round_cap: integer, 3 by default
  - repository_changes*: [`RepositoryChange`], one per repository of [Plan-BR-1], in the order in which they are merged
  - waits_for*: the questions of its change that came up while it was implemented, each with the part that waits for it
    - question: [`ChangeQuestion`]
    - part: string(255), the part of the plan that waits for it, e.g. `code:shop-api`
  - reviews*: [`Review`], none unless a person or a skill of the team puts one in
  - team_steps*: [`TeamStep`], none unless a person or a skill of the team puts one in

## Rules

### Plan-BR-1: Its repositories follow from what it changes

A plan names no repositories by choice: they are that of the hub, always, and those of the projects whose code it changes, each once, however many projects of it are changed. When nothing changes in that of the hub, no specification, no flag, and no file, it has a branch and no pull request.

- status: approved

### Plan-BR-2: Its last check trusts no result

The tool checks of the hub are those of every part once more; they run again, and take none of their results as they are written, since a plan is a file that anyone can edit.

- status: approved

[`Change`]: Change.md
[`hub/Hub`]: ../../hub/model/Hub.md
[`CheckLoop`]: CheckLoop.md
[`CodeChange`]: CodeChange.md
[`CheckResult`]: CheckResult.md
[`RepositoryChange`]: RepositoryChange.md
[Plan-BR-1]: #plan-br-1-its-repositories-follow-from-what-it-changes
[`ChangeQuestion`]: ChangeQuestion.md
[`Review`]: Review.md
[`TeamStep`]: TeamStep.md
