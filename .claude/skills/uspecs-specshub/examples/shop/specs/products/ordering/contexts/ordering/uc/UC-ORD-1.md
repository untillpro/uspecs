# UC-ORD-1: Fill the cart

The same on the phone of a guest and at the kiosk, but for the order type, which only the kiosk asks for: the steps with no `channels` happen on both.

- upstreams:
  - [G-5]
  - [ProductManagement]
- status: proposed
- primary_actor: [`Guest`]
- channels: [`Kiosk`], [`TableQR`]
- precondition: The kitchen is open
- success_guarantee: The [`Cart`] holds the articles that the guest wants
- minimal_guarantee: Nothing is ordered yet

## main

1. [`Guest`] opens an article of the menu
2. System shows its price and its options
3. [`Guest`] adds the article to the [`Cart`]
   - outcomes: [`Cart`].lines
4. System shows the total of the [`Cart`]

- ending: success

## 1a. At the kiosk, the guest chooses the order type first

1. [`Guest`] chooses the order type of the [`Cart`], to eat in or to take away
   - channels: [`Kiosk`]
   - outcomes: [`Cart`].order_type

- ending: back
- back_to: 1

[G-5]: ../../../goals/G-5.md
[ProductManagement]: ../../../origins/ProductManagement.md
[`Guest`]: ../../../actors/Guest.md
[`Kiosk`]: ../../../channels/Kiosk.md
[`TableQR`]: ../../../channels/TableQR.md
[`Cart`]: ../model/Cart.md
