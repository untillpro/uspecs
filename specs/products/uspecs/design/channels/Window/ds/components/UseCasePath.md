# UseCasePath: Use case path

A path of a use case as a card on the page of the use case, main or an extension: its rail on the left in the colour of how it ends, grey back to a step, green success, and red fail; its head on the ground of the side bar, its twisty, its label in mono on a grey pill, a dark one for the main path, its condition, its upstreams, muted, the sign of how far it is implemented, its tooltip the Scenarios that check it, none for a path with no Scenario, where it starts, at a step, at any step, or, for the main path, its number of steps, and its ending, a status badge, back with the step it goes back to; a click on the head folds the path to its head, or unfolds it; then where it applies, muted, its variants and its settings, each on a line of its own, and its steps, each its number in a circle, its text, in the face of a description, the mark of an open question of before 0.35 in it marked, and under it, small and muted, the channels that it names, when they are not all those of its use case, the interaction contexts that support it, and its outcomes; then the open questions and the decisions of the path, which stand after its steps, a box each, [`Window/OpenQuestion`]. On the main path, under each step, a chip of each extension that starts at it, its label and how it ends, ↩ and the step it goes back to, ✕ fail, or ✓ success, on the weak ground of that colour, grey for back, its condition as its tooltip, a click going to its card, unfolded and marked for a moment; and the chips of the extensions of any step in its head, after at any step. The main path is neutral, as an extension is, its border stronger, so that colour on it means an ending only.

- upstreams:
  - [Maxim]
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- when: the person reads how a use case runs, its main path or one of its extensions, step by step
- tag: `win-uc-path`
- uses: [`Window/KindTile`], [`Window/OpenQuestion`], [`Window/ProgressSign`], [`Window/StatusBadge`]

[`Window/OpenQuestion`]: OpenQuestion.md
[Maxim]: ../../../../../origins/Maxim.md
[USPECSUI]: ../../../../../origins/USPECSUI.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
[`Window/StatusBadge`]: StatusBadge.md
