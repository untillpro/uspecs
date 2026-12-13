# Order

A [`Cart`] placed in the [`POS`] as one unit.

- status: approved
- type: Entity
- identity: the POS order number, shown to the guest after placement
- fields:
  - order_type: [`OrderType`]
  - lines+: [`CartLine`], the lines of the cart at placement
  - table?: string(20), table QR only; the order goes on the [`OpenTab`] of that table

[`Cart`]: Cart.md
[`POS`]: ../../../actors/POS.md
[`OrderType`]: OrderType.md
[`CartLine`]: CartLine.md
[`OpenTab`]: OpenTab.md
