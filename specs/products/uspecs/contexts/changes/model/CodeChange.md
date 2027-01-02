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

[`Plan`]: Plan.md
[`hub/Project`]: ../../hub/model/Project.md
[`Modification`]: Modification.md
[`CheckLoop`]: CheckLoop.md
