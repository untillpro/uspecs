# ItemTable: Item table

A section of a page that lists items or groups: its heading with its count, then a row each, the chip of an item or a group, with the sign of how far a goal, a use case, a Scenario, or an item that writes it is implemented, and the sign of one that contradicts a source, its name or the first sentence of what it holds, its kind, and its status; None when it has none.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- when: a page lists items, groups, format errors, or open questions that the thing of the page does not link itself, such as what links it
- tag: `win-item-table`
- uses: [`Window/KindTile`], [`Window/ProgressSign`], [`Window/StatusBadge`]

[USPECSUI]: ../../../../../origins/USPECSUI.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
[`Window/StatusBadge`]: StatusBadge.md
