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
  - status: one of `Open`, `PartlyPaid`, `Paid`, computed by [Bill-BR-1]

## Rules

### Bill-BR-1: Its status

The status of a bill follows from what of its lines is paid, as the table says.

- upstreams: [ProductManagement]
- status: approved

| `lines.payment` of the [`Bill`] | → `status` of the [`Bill`] |
| ------------------------------- | -------------------------- |
| all `Paid`                      | `Paid`                     |
| none `Paid` or `PartlyPaid`     | `Open`                     |
| -                               | `PartlyPaid`               |

- The first row that matches gives the outcome

[`OpenTab`]: ../../ordering/model/OpenTab.md
[`BillLine`]: BillLine.md
[Bill-BR-1]: #bill-br-1-its-status
[ProductManagement]: ../../../origins/ProductManagement.md
[`Bill`]: Bill.md
