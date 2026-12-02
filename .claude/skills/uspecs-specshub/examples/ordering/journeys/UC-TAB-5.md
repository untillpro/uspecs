# UC-TAB-5: Order and pay at the table

- upstreams: [G-5], [ProductManagement]
- status: proposed
- primary_actor: [`TableGuest`]
- channels: [`TableQR`]
- precondition: The guest sits at a table with a QR code
- success_guarantee: The guest's orders are on the open tab of the table, and its bill is settled
- minimal_guarantee: An unpaid open tab stays in the [`POS`], for staff to close

## main

1. [UC-TAB-1] Order to the open tab
2. [UC-TAB-3] Settle the bill

- ending: success

[G-5]: ../goals/G-5.md
[ProductManagement]: ../origins/ProductManagement.md
[`TableGuest`]: ../actors/TableGuest.md
[`TableQR`]: ../channels/TableQR.md
[`POS`]: ../actors/POS.md
[UC-TAB-1]: ../contexts/ordering/uc/UC-TAB-1.md
[UC-TAB-3]: ../contexts/payment/uc/UC-TAB-3.md
