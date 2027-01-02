# CodeChange: Code change

The change of the code of one project, with its tests.

- status: approved
- type: Entity
- identity: its project, within its plan
- owner: [`Plan`]
- fields:
  - project: [`hub/Project`]
  - modifications*: [`Modification`], one per component that it adds, changes, moves, or removes, and per file that belongs to none
  - check_loop: [`CheckLoop`]
  - committed: bool, true once it is committed and pushed to its branch, and false again when it is changed

## Rules

### CodeChange-BR-1: It is committed only once the tool and the agent have checked it

A code change is committed only when all its modifications and their tests are written, and, in one round of its check loop, its tool checks are `Passed` or `Accepted`, every one of its agentic checks is `Kept`, and every one of its agentic reviews is `Done`.

- status: approved

[`Plan`]: Plan.md
[`hub/Project`]: ../../hub/model/Project.md
[`Modification`]: Modification.md
[`CheckLoop`]: CheckLoop.md
