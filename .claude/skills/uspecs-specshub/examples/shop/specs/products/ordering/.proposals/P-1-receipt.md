# P-1: What a receipt shows

## Problem

What the receipt of a paid bill shows has no element that types it: its lines, its total, its tip, and its VAT.

- Seen in: R-QR-13, the hosted receipt and the emailed receipt
- Rule: none; a ModelElement has fields, not the sections and totals of a document
- Met in: before specshub 0.6, when the versions had no number
- Closed in: specshub 0.6

## Before

The workaround, as the specification had it: [UC-TAB-3-R1](../contexts/payment/uc/UC-TAB-3.md#uc-tab-3-r1-receipt-options) says where the receipt goes, not what it shows.

```markdown
### UC-TAB-3-R1: Receipt options

The receipt is on screen, as a QR code to a hosted receipt, and optionally by email.
```

## After

The items once the model changed, as the specification has them: the receipt is a ValueObject, [`Receipt`](../contexts/payment/model/Receipt.md), which the last step of [UC-TAB-3](../contexts/payment/uc/UC-TAB-3.md) shows; UC-TAB-3-R1 still says where it goes.

```markdown
7. System shows a confirmation and a [`Receipt`] ([UC-TAB-3-R1], [UC-TAB-3-R2])
```

```markdown
# Receipt

What a guest gets once a payment succeeds: on screen, as a hosted receipt behind a QR code, and by email.

- status: proposed
- type: ValueObject
- fields:
  - lines+: [`BillLine`], the lines of the [`Bill`] it pays
  - share?: [`Share`], the part of the bill that the guest pays, when it is one
  - total: decimal, 2 decimal places, computed by [Receipt-BR-1]
  - tip?: [`Tip`]
  - vat+: one per VAT rate of its lines, as the POS bill gives it
    - rate: decimal, 1 decimal place, a percentage
    - amount: decimal, 2 decimal places
```

## Change

A kind of ModelElement for a document, with its sections and its computed fields; closed otherwise in 0.6: a document is the Entity it records, or a ValueObject when it is not kept, with the fields it shows, see Model elements of `format/model.md`.
