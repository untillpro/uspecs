# RepositoryChange: Repository change

What a plan does in one repository: its branch, and the pull request that brings it to the default branch.

- status: approved
- type: Entity
- identity: its repository, within its plan
- owner: [`Plan`]
- fields:
  - repository?: [`hub/Repository`]; none for the repository of a hub with no project in it, which is no `Repository` by [Repository-BR-2], and has a branch and a pull request all the same
  - branched: bool, true once its branch and its worktree are made
  - pull_request_url?: string(2000), the web page of its pull request; none until it is opened
  - agentic_reviews*: [`AgenticReview`], by a program, e.g. Copilot, one by default, none when a rule of the project says so, or for the hub a skill of the team
  - ci_checks?: the checks that the environment runs on its pull request by itself, e.g. the build and the tests; there by default, none when a rule of the project says so, or for the hub a skill of the team
    - passed: bool, false again once the pull request is changed
    - result?: string(255), what the coding agent read in the environment, e.g. "4 of 4 passed"
  - round: integer, the round of its CI checks and its agentic reviews, 1 at first
  - round_cap: integer, 3 by default
  - merged: bool, true once its pull request is merged
  - cleaned: bool, true once its branch and its worktree are deleted, or left as the team keeps them

[`Plan`]: Plan.md
[`hub/Repository`]: ../../hub/model/Repository.md
[Repository-BR-2]: ../../hub/model/Repository.md#repository-br-2-the-repositories-of-a-hub
[`AgenticReview`]: AgenticReview.md
