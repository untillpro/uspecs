# Share

The part of a [`Bill`] that one guest pays.

- status: approved
- type: ValueObject
- fields:
  - split: one of `Equal`, `PerItem`
  - payers?: integer, 2 or more, equal split only; the chosen number of payers
  - amount: decimal, 2 decimal places

[`Bill`]: Bill.md
