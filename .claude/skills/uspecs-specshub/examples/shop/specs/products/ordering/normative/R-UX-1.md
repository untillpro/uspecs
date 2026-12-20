# R-UX-1: Menu-first QR app

The QR app does not reuse the full-screen linear flow of the kiosk; it is a scrollable menu with an always-visible cart.

- upstreams:
  - [G-5]
  - [PRD]
    - part: §9.1
- status: approved
- channels: [`TableQR`]

// TODO([ProductManagement]): vagueness: must the cart stay in view on a phone 360 px wide? On version 1.4.0 it scrolls out of view with the menu, once the guest has scrolled past the first category.

[G-5]: ../goals/G-5.md
[PRD]: ../origins/PRD.md
[`TableQR`]: ../channels/TableQR.md
[ProductManagement]: ../origins/ProductManagement.md
