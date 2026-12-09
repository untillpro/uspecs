# BR-4: Eat-in table orders

Table QR orders are always eat-in.

- upstreams:
  - [PRD]
    - part: R-POS-5
- status: approved

Where the guest orders sets the type of the order:

| Where the guest orders                               | [`OrderType`]         |
| ---------------------------------------------------- | --------------------- |
| at a table, by its [`ordering/QRCode`] | `EatIn`               |
| at the kiosk                                         | `EatIn` or `TakeAway` |

- A guest who takes the food away after all has the staff change it to `TakeAway` at the [`POS`]
- The order goes on the [`OpenTab`] of its table, see [UC-TAB-1]

[PRD]: ../origins/PRD.md
[`OrderType`]: ../contexts/ordering/model/OrderType.md
[`ordering/QRCode`]: ../contexts/ordering/model/QRCode.md
[`POS`]: ../actors/POS.md
[`OpenTab`]: ../contexts/ordering/model/OpenTab.md
[UC-TAB-1]: ../contexts/ordering/uc/UC-TAB-1.md
