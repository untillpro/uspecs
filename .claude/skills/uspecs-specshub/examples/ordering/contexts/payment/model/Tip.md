# Tip

An optional amount that a guest adds to a payment.

- status: approved
- type: ValueObject
- fields:
  - amount: decimal, 2 decimal places, on top of the amount being paid
  - basis: one of `Preset`, `Custom`: a percentage of [`TipPreset`], or a custom amount

## Rules

### Tip-BR-1: A preset tip is on the amount paid

The amount of a tip of the basis `Preset` is a percentage of the amount being paid, as its [`TipPreset`] gives it.

- upstreams:
  - [PRD]
    - part: R-QR-12
- status: proposed

E.g. a guest in Austria who pays 20.00 of an outstanding 54.50, with the middle preset, tips 2.00, not 5.45.

[`TipPreset`]: TipPreset.md
[PRD]: ../../../origins/PRD.md
