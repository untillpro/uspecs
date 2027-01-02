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
  - repository_changes*: [`RepositoryChange`], one per repository of [Plan-BR-2], in the order in which they are merged
  - waits_for*: where it waits for a question of its change
    - question: [`ChangeQuestion`]
    - part: string(255), the part of the plan that it stands after, e.g. `project:shop-api`
  - reviews*: [`Review`], none unless a person or a skill of the team puts one in
  - team_steps*: [`TeamStep`], none unless a person or a skill of the team puts one in

## Rules

### Plan-BR-1: A person has it implemented

The coding agent implements a plan only when a person asks for it, which accepts the plan. Before that, no code is written by it: only the worktree of its hub is there, with the specifications that were updated while the change was discussed; the branch and the worktree of a code repository are made when its code starts. It starts only once the tool checks of the plan are `Passed` or `Accepted`, its agentic reviews are `Done`, and no idea of the change is open, [Idea-BR-2]. When the plan is corrected later, these checks are done again before the work goes on, the review for what was corrected alone.

- status: approved

### Plan-BR-2: Its repositories follow from what it changes

A plan names no repositories by choice: they are that of the hub, always, and those of the projects whose code it changes, each once, however many projects of it are changed. When nothing changes in that of the hub, no specification, no flag, and no file, it has a branch and no pull request.

- status: approved

### Plan-BR-3: It stops at what is open

Nothing that stands in a plan after an open question, an open review, or an open step of the team is done before that is answered, accepted, or done. When it has none, the coding agent goes on by itself, its merges and its clean-up included: a team that wants to see the result before it is merged puts a review there.

- status: approved

### Plan-BR-4: Its specifications are checked together, before the code

No code is written before, in one round of the check loop of the specifications, the tool checks are `Passed` or `Accepted`, every agentic check is `Kept`, and every agentic review is `Done`, and what it corrected is committed and pushed; so a contradiction between two of them, or something forgotten in them, is found before any code is written by it. Code that is the checker of these specifications comes first, and is the one exception.

- status: approved

### Plan-BR-5: It is checked as a whole before anything is merged

None of its pull requests is merged before its specifications are checked together, [Plan-BR-4], each of its code changes is committed and pushed, its implemented Scenarios are committed, and the tool checks of the hub are `Passed` or `Accepted`.

- status: approved

### Plan-BR-6: Its last check trusts no result

The tool checks of the hub are those of every part once more; they run again, and take none of their results as they are written, since a plan is a file that anyone can edit.

- status: approved

### Plan-BR-7: Its hub is merged last

The pull request of the repository of the hub is merged after those of its code, so that the hub never says of a Scenario that it is implemented while its code is not merged.

- status: approved

[`Change`]: Change.md
[`hub/Hub`]: ../../hub/model/Hub.md
[`CheckLoop`]: CheckLoop.md
[`CodeChange`]: CodeChange.md
[`CheckResult`]: CheckResult.md
[`RepositoryChange`]: RepositoryChange.md
[Plan-BR-2]: #plan-br-2-its-repositories-follow-from-what-it-changes
[`ChangeQuestion`]: ChangeQuestion.md
[`Review`]: Review.md
[`TeamStep`]: TeamStep.md
[Idea-BR-2]: Idea.md#idea-br-2-none-is-open-when-a-plan-is-implemented
[Plan-BR-4]: #plan-br-4-its-specifications-are-checked-together-before-the-code
