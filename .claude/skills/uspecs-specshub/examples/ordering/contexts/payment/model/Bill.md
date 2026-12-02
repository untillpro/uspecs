# Bill

The POS view of the [`OpenTab`] of a table, with its paid and outstanding amounts.

- status: approved
- type: Entity
- identity: its table; one bill per [`OpenTab`]
- fields:
  - lines+: [`BillLine`]
  - running_total: decimal, 2 decimal places
  - paid: decimal, 2 decimal places
  - outstanding: decimal, 2 decimal places

[`OpenTab`]: ../../ordering/model/OpenTab.md
[`BillLine`]: BillLine.md
