# UC-TAB-1: Order to the open tab

- upstreams:
  - [G-5]
  - [PRD]
    - part: R-POS-9
- status: approved
- applies_when: [`QRCode`].features has `Ordering`
- primary_actor: [`TableGuest`]
- channels: [`TableQR`]
- precondition: The kitchen is open
- success_guarantee: The [`Order`] is on the [`OpenTab`] of the table in the [`POS`]
- minimal_guarantee: An [`Order`] is either on the [`OpenTab`], or not placed at all

## main

1. [`TableGuest`] scans the [`QRCode`] on the table ([UC-TAB-1-R1])
2. System shows the menu for that table
3. [`TableGuest`] fills a [`Cart`] from the menu
   - outcomes: [`Cart`]
4. [`TableGuest`] places the [`Cart`] as an [`Order`]
   - outcomes: [`Cart`] `Placed`, new [`Order`]
5. System adds the [`Order`] to the [`OpenTab`] of the table in the [`POS`], as eat-in and with no payment ([BR-2], [BR-4])
6. System shows the POS order number

- ending: success

## 5a. The POS can't be reached

1. System shows that ordering is unavailable

- ending: fail

## Requirements

### UC-TAB-1-R1: Session bound to the table

The QR code of a table opens the app for its tenant, location, and table.

- upstreams:
  - [PRD]
    - part: R-QR-2
- status: approved

The tenant, the location, and the table are in the code itself, so that the guest needs no login; [UC-TAB-1.feature](../verification/UC-TAB-1.feature) tests it with the order that goes on the open tab of the table scanned.

[G-5]: ../../../goals/G-5.md
[PRD]: ../../../origins/PRD.md
[`QRCode`]: ../model/QRCode.md
[`TableGuest`]: ../../../actors/TableGuest.md
[`TableQR`]: ../../../channels/TableQR.md
[`Order`]: ../model/Order.md
[`OpenTab`]: ../model/OpenTab.md
[`POS`]: ../../../actors/POS.md
[UC-TAB-1-R1]: #uc-tab-1-r1-session-bound-to-the-table
[`Cart`]: ../model/Cart.md
[BR-2]: ../../../normative/BR-2.md
[BR-4]: ../../../normative/BR-4.md
