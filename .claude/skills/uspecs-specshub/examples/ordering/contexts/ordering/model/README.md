# Model

The terms of the language of this context, which its use cases act on.

## Items

| ID             | Type        | Definition                                                                                        |
| -------------- | ----------- | ------------------------------------------------------------------------------------------------- |
| [`Cart`]       | Entity      | The articles a guest has chosen but not ordered yet.                                              |
| [`CartLine`]   | ValueObject | An article a guest has chosen, with its options and its quantity.                                 |
| [`CartStatus`] | Enum        | Whether a cart is still being filled, or placed as an order.                                      |
| [`OpenTab`]    | Entity      | The orders of a table that are not paid yet, kept in the [`POS`]. Its [`Bill`] is in [`payment`]. |
| [`Order`]      | Entity      | A [`Cart`] placed in the [`POS`] as one unit.                                                     |
| [`OrderType`]  | Enum        | Whether the guest eats in the venue or takes the order away.                                      |

[`Cart`]: Cart.md
[`CartLine`]: CartLine.md
[`CartStatus`]: CartStatus.md
[`OpenTab`]: OpenTab.md
[`POS`]: ../../../actors/POS.md
[`Bill`]: ../../payment/model/Bill.md
[`payment`]: ../../payment/README.md
[`Order`]: Order.md
[`OrderType`]: OrderType.md
