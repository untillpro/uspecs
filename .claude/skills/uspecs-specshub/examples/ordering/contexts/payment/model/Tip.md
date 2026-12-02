# Tip

An optional amount that a guest adds to a payment.

- status: approved
- type: ValueObject
- fields:
  - amount: decimal, 2 decimal places, on top of the amount being paid
  - basis: one of `Preset`, `Custom`: a preset percentage, or a custom amount
