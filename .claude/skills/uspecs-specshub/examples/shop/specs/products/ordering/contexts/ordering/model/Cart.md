# Cart

The articles a guest has chosen but not ordered yet.

- status: approved
- type: Entity
- identity: the session of the guest; one cart per session
- fields:
  - lines*: [`CartLine`], the articles chosen, each with its options and quantity
  - order_type?: [`OrderType`], chosen at the kiosk; at a table, every order is to eat in
  - total: decimal, 2 decimal places, priced by the [`POS`]
  - status: [`CartStatus`]
- transitions of status:
  - Open -> Placed: the cart is placed in the POS as an [`Order`]

[`CartLine`]: CartLine.md
[`OrderType`]: OrderType.md
[`POS`]: ../../../actors/POS.md
[`CartStatus`]: CartStatus.md
[`Order`]: Order.md
