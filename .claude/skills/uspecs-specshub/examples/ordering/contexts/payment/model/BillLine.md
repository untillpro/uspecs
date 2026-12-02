# BillLine

One ordered article on a [`Bill`], with how many of its pieces are paid.

- status: approved
- type: Entity
- identity: its line on the POS bill
- owner: [`Bill`]
- fields:
  - article: string(100), the ordered article, as the POS bill names it
  - quantity: integer, 1 or more, the number of pieces
  - price: decimal, 2 decimal places
  - paid_pieces: integer, from 0 to its quantity, shown as "1 of 2 paid"

[`Bill`]: Bill.md
