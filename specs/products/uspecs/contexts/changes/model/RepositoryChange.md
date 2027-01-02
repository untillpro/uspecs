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

## Rules

### RepositoryChange-BR-1: It is merged only once its CI checks pass and its reviews are accepted

A pull request is merged only when its CI checks have passed, if it has any, and no review of it in the plan is open, agentic or of a person: one that has not come yet is waited for, that of a program up to 30 minutes, after which a person decides; one without reviews waits for none.

- status: approved

So a merge that somebody orders while a review is on its way waits, or whoever orders it is told so, and decides.

### RepositoryChange-BR-2: One per repository

A plan has one branch and one pull request in each repository that it changes, also when it changes several projects there.

- status: approved

### RepositoryChange-BR-3: It is cleaned up last, and loses no work

The branches and the worktrees of a plan are deleted only once all its pull requests are merged, that of the hub last, and one with work that is not merged, e.g. a file not committed, is left as it is.

- status: approved

[`Plan`]: Plan.md
[`hub/Repository`]: ../../hub/model/Repository.md
[Repository-BR-2]: ../../hub/model/Repository.md#repository-br-2-the-repositories-of-a-hub
[`AgenticReview`]: AgenticReview.md
