# Receipt

What a guest gets once a payment succeeds: on screen, as a hosted receipt behind a QR code, and by email.

- status: proposed
- type: ValueObject
- fields:
  - lines+: [`BillLine`], the lines of the [`Bill`] it pays
  - share?: [`Share`], the part of the bill that the guest pays, when it is one
  - total: decimal, 2 decimal places, computed by [Receipt-BR-1]
  - tip?: [`Tip`]
  - vat+: one per VAT rate of its lines, as the POS bill gives it
    - rate: decimal, 1 decimal place, a percentage
    - amount: decimal, 2 decimal places

## Rules

### Receipt-BR-1: Its total

The total of a receipt is the amount that the guest paid, its share or the whole bill, with its tip, if any.

- upstreams:
  - [PRD]
    - part: R-QR-13
- status: proposed

[`BillLine`]: BillLine.md
[`Bill`]: Bill.md
[`Share`]: Share.md
[Receipt-BR-1]: #receipt-br-1-its-total
[`Tip`]: Tip.md
[PRD]: ../../../origins/PRD.md
