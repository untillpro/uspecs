# Payment

One attempt by a guest to pay.

- status: approved
- type: Entity
- identity: its record in the payment reporting of the POS; the product keeps no ledger of its own
- fields:
  - amount: decimal, 2 decimal places
  - tip?: [`Tip`]
  - method: string(50), an online method on the phone, as the payment provider names it
  - status: [`PaymentStatus`]
- transitions of status:
  - Started -> Succeeded: the payment provider approves it, or its webhook confirms it
  - Started -> Declined: the bank declines it
  - Started -> Cancelled: the guest cancels it

[`Tip`]: Tip.md
[`PaymentStatus`]: PaymentStatus.md
