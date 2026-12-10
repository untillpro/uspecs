# Shell

One column on the guest's phone: the venue and the table at the top, the interaction context in the middle, and the button of the bill at the bottom, which opens the bill from anywhere.

- upstreams: [ProductManagement]
- status: proposed
- component: [`TableQR/Frame`]
- start:
  - [`TableQR/Menu`], when the guest scans the QR code on the table
- themes: light, dark
- ds: shop

[ProductManagement]: ../../../origins/ProductManagement.md
[`TableQR/Frame`]: ds/components/Frame.md
[`TableQR/Menu`]: ic/Menu.md
