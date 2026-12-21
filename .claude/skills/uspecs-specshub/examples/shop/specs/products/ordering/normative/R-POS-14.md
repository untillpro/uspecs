# R-POS-14: Tip in EFT Tips

A tip is sent to the POS with the payment, in field EFT Tips.

- upstreams:
  - [PRD]
    - part: R-POS-14
- status: approved

> [!WARNING]
> **Q-4**: is a tip sent to the POS when the venue lets no guest tip?
> - owner: [ProductManagement]
> - kind: contradiction
> - severity: low
> - quote:
>   - [R-POS-14]: "A tip is sent to the POS with the payment, in field EFT Tips"
>   - [UC-TAB-3], step 3a1: "System leaves the tip out, and the guest pays the amount alone"
> - problem: both hold when a venue lets no guest tip: [R-POS-14] sends a tip with every payment, and path 3a of [UC-TAB-3] leaves it out
> - proposed: no; [R-POS-14] says "A tip, if the guest adds one, is sent to the POS with the payment, in field EFT Tips"

[PRD]: ../origins/PRD.md
[ProductManagement]: ../origins/ProductManagement.md
[UC-TAB-3]: ../contexts/payment/uc/UC-TAB-3.md
[R-POS-14]: R-POS-14.md
