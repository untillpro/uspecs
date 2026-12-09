# UC-TAB-2: Check the bill

- upstreams:
  - [G-5]
  - [PRD]
    - part: R-QR-8
- status: approved
- applies_when: [`ordering/QRCode`].features has `CheckBill`
- primary_actor: [`TableGuest`]
- channels: [`TableQR`]
- precondition: The [`TableGuest`] has scanned the [`ordering/QRCode`] of the table
- success_guarantee: The guest has seen the [`Bill`] as the [`POS`] holds it
- minimal_guarantee: The guest never sees a [`Bill`] that differs from the one in the [`POS`]

## main

1. [`TableGuest`] opens the [`Bill`] of the table
2. System shows the [`BillLine`]s, the running total, and the paid and outstanding amounts, read live from the [`POS`] ([R-POS-11], [KB-1])

- ending: success

## 2a. The POS can't be reached

1. System shows that the bill is unavailable

- ending: fail

[G-5]: ../../../goals/G-5.md
[PRD]: ../../../origins/PRD.md
[`ordering/QRCode`]: ../../ordering/model/QRCode.md
[`TableGuest`]: ../../../actors/TableGuest.md
[`TableQR`]: ../../../channels/TableQR.md
[`Bill`]: ../model/Bill.md
[`POS`]: ../../../actors/POS.md
[`BillLine`]: ../model/BillLine.md
[R-POS-11]: ../../../normative/R-POS-11.md
[KB-1]: ../../../knowledge/KB-1.md
