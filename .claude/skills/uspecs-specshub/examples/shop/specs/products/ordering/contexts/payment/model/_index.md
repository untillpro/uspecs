# Model

The terms of the language of this context, which its use cases act on.

## Items

| ID                | Type        | Definition                                                                                                |
| ----------------- | ----------- | --------------------------------------------------------------------------------------------------------- |
| [`Bill`]          | Entity      | The POS view of the [`OpenTab`] of a table, with its paid and outstanding amounts.                        |
| [`BillLine`]      | Entity      | One ordered article on a [`Bill`], with how many of its pieces are paid.                                  |
| [`Payment`]       | Entity      | One attempt by a guest to pay.                                                                            |
| [`PaymentStatus`] | Enum        | Where an attempt to pay is: started, or how it ended.                                                     |
| [`Receipt`]       | ValueObject | What a guest gets once a payment succeeds: on screen, as a hosted receipt behind a QR code, and by email. |
| [`Share`]         | ValueObject | The part of a [`Bill`] that one guest pays.                                                               |
| [`Tip`]           | ValueObject | An optional amount that a guest adds to a payment.                                                        |
| [`TipPreset`]     | Lookup      | The percentages that a guest picks a preset tip from, by the country of the venue.                        |

[`Bill`]: Bill.md
[`OpenTab`]: ../../ordering/model/OpenTab.md
[`BillLine`]: BillLine.md
[`Payment`]: Payment.md
[`PaymentStatus`]: PaymentStatus.md
[`Receipt`]: Receipt.md
[`Share`]: Share.md
[`Tip`]: Tip.md
[`TipPreset`]: TipPreset.md
