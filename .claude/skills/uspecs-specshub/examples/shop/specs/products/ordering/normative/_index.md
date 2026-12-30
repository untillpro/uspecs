# Rules and requirements

A business rule is a rule of the business that the product enforces, and a requirement is what the product must do.

The requirements are what the product needs from the POS and from the payment provider, and, in their groups, what it is built on, [R-ARCH-1], and how its QR app looks and behaves, [R-UX-1]; the other requirements of PRD 1.0 in this example are each needed by one use case, so they are the text of its steps or its UCRequirements.

## Ungrouped

| ID         | Type        | Name                                        | Status   |
| ---------- | ----------- | ------------------------------------------- | -------- |
| [BR-2]     | Rule        | Open tab for table orders                   | approved |
| [BR-4]     | Rule        | Eat-in table orders                         | approved |
| [BR-10]    | Rule        | The POS balance decides                     | approved |
| [BR-11]    | Rule        | Tip at the POS after the payment            | rejected |
| [R-PAY-6]  | Requirement | Online payment through the payment provider | approved |
| [R-PAY-7]  | Requirement | Payment confirmed by webhook                | approved |
| [R-PAY-11] | Requirement | MB WAY in Portugal                          | proposed |
| [R-PAY-12] | Requirement | EPS in Austria                              | proposed |
| [R-PAY-13] | Requirement | Tip shared by the waiters                   | deferred |
| [R-POS-11] | Requirement | Live open bill                              | approved |
| [R-POS-12] | Requirement | Payments written back                       | approved |
| [R-POS-13] | Requirement | Concurrent payments                         | approved |
| [R-POS-14] | Requirement | Tip in EFT Tips                             | proposed |
| [R-POS-15] | Requirement | Payment confirmed by webhook written back   | approved |

## Architecture: what the product is built on, and what it holds to as a whole

| ID         | Type        | Name         | Status   |
| ---------- | ----------- | ------------ | -------- |
| [R-ARCH-1] | Requirement | No card data | approved |

## UI and UX: how the screens of the product look and behave as a whole

| ID       | Type        | Name              | Status   |
| -------- | ----------- | ----------------- | -------- |
| [R-UX-1] | Requirement | Menu-first QR app | approved |

[R-ARCH-1]: R-ARCH-1.md
[R-UX-1]: R-UX-1.md
[BR-2]: BR-2.md
[BR-4]: BR-4.md
[BR-10]: BR-10.md
[BR-11]: BR-11.md
[R-PAY-6]: R-PAY-6.md
[R-PAY-7]: R-PAY-7.md
[R-PAY-11]: R-PAY-11.md
[R-PAY-12]: R-PAY-12.md
[R-PAY-13]: R-PAY-13.md
[R-POS-11]: R-POS-11.md
[R-POS-12]: R-POS-12.md
[R-POS-13]: R-POS-13.md
[R-POS-14]: R-POS-14.md
[R-POS-15]: R-POS-15.md
