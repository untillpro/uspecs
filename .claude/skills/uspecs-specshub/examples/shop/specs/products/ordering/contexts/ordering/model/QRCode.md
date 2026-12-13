# QRCode

The code on a table that the guest scans with a phone to open the app for that table, with no app to install, and what the venue lets its guests do there (PRD 1.0).

- status: approved
- type: Entity
- identity: its code, printed on the table
- fields:
  - table: string(20), the table of the POS that it opens
  - features*: one of `Ordering`, `CheckBill`, `Payment`, what the guests may do at the table, as the venue sets it
  - tips: bool, whether the guests may add a tip when they pay
