# OpenTab

The orders of a table that are not paid yet, kept in the [`POS`]. Its [`Bill`] is in [`payment`].

- status: approved
- type: Entity
- identity: its table
- fields:
  - table: string(20), the table that the QR code is bound to
  - orders+: [`Order`]

[`POS`]: ../../../actors/POS.md
[`Bill`]: ../../payment/model/Bill.md
[`payment`]: ../../payment/README.md
[`Order`]: Order.md
