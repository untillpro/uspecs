# R-POS-12: Payments written back

Each payment is written back to the bill in the POS once it succeeds; a payment declined or cancelled is not.

- upstreams:
  - [PRD]
    - part: R-POS-12
- status: approved

> [!NOTE]
> **Q-5**: is a payment written back to the POS only once it succeeds, or also when it is declined?
> - decided_by: [ProductManagement]
> - decided_on: 2026-12-20
> - decision: only once it succeeds, as the POS holds the bill and its payments, not the attempts

[PRD]: ../origins/PRD.md
[ProductManagement]: ../origins/ProductManagement.md
