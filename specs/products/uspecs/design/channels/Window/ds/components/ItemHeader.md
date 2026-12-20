# ItemHeader: Item header

The head of a page: the kind line, the kind tile and the kind in words, its context or its channel, its product, and its file; the ID in mono and the name, its status, of a goal, a use case, a Scenario, or an item that writes it, how far it is implemented, its sign and, muted, its count, e.g. 2 of 3 Scenarios implemented, or its word, the sign of a contradiction with a source, when it states one, its actions, and its star, none on a folder or a file of a project, `dir` or `file`, which are not starred; its description; and its fields, each a label and its value, the links in the accent.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- when: a page opens, and the person must see first what it is about, and how far it is agreed and implemented
- tag: `win-item-header`
- uses: [`Window/ContradictsSign`], [`Window/KindTile`], [`Window/ProgressSign`], [`Window/StatusBadge`]

[USPECSUI]: ../../../../../origins/USPECSUI.md
[`Window/ContradictsSign`]: ContradictsSign.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
[`Window/StatusBadge`]: StatusBadge.md
