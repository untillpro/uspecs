# ProgressList: List of the progress

The goals of a product, those that refine a goal, the use cases of a goal, or the Scenarios of a use case, a row each with how far it is implemented: first, over goals and use cases, what the use cases come to, e.g. 3 of 12 use cases implemented, each counted once, and how many have each sign, which says what the sign means; then the rows, each deeper than the one over it, its twisty, its sign, its chip, its name, what is of note, muted, and its count at the right end. A goal, its name in bold, has before its count a bar, a segment per use case, green and full when it is implemented, half when partly, and grey otherwise, and opens to the goals that refine it, each such a row, then to its use cases, those of the goals under it in its bar and its count too; the use cases of no goal are a last row, with no sign and no chip; a use case, with the sign of what it contradicts in its sources after its chip, if any, its status when it is not approved, how many of its Scenarios are verified, how many of its paths have none, and the requirement by which it is of the goal when it does not name it itself, opens to its Scenarios; a Scenario has the paths and the requirements that it checks on grey pills before its chip, and its word at the right end; and a path with no Scenario its pill and its condition, muted, as what is not counted is. A click on a row with rows under it opens it, or folds it, folded at first, and a click on a chip opens the page of its item.

- upstreams: [Maxim]
- status: approved
- when: the person asks how far a product, a goal, or a use case is implemented, and what is missing
- tag: `win-progress-list`
- uses: [`Window/ContradictsSign`], [`Window/KindTile`], [`Window/ProgressSign`]

[Maxim]: ../../../../../origins/Maxim.md
[`Window/ContradictsSign`]: ContradictsSign.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
