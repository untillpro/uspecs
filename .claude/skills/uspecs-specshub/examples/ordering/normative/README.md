# Rules, requirements, and knowledge

A business rule is a rule of the business that the product enforces, a requirement is what the product must do, and knowledge is a fact that it relies on but does not enforce.

The requirements are what the product needs from the POS and from the payment provider; the other requirements of PRD 1.0 in this example are each needed by one use case, so they are the text of its steps or its UCRequirements.

## Ungrouped

| ID         | Type        | Name                                        | Status   |
| ---------- | ----------- | ------------------------------------------- | -------- |
| [BR-2]     | Rule        | Open tab for table orders                   | approved |
| [BR-4]     | Rule        | Eat-in table orders                         | approved |
| [BR-10]    | Rule        | The POS balance decides                     | approved |
| [KB-1]     | Knowledge   | POS bill API                                | approved |
| [R-PAY-6]  | Requirement | Online payment through the payment provider | approved |
| [R-PAY-7]  | Requirement | Payment confirmed by webhook                | approved |
| [R-PAY-11] | Requirement | MB WAY in Portugal                          | proposed |
| [R-PAY-12] | Requirement | EPS in Austria                              | proposed |
| [R-POS-11] | Requirement | Live open bill                              | approved |
| [R-POS-12] | Requirement | Payments written back                       | approved |
| [R-POS-13] | Requirement | Concurrent payments                         | approved |
| [R-POS-14] | Requirement | Tip in EFT Tips                             | approved |

## Payment provider: the facts about the payment provider that the product relies on

| ID     | Type      | Name               | Status   |
| ------ | --------- | ------------------ | -------- |
| [KB-2] | Knowledge | No setup per venue | approved |

[BR-2]: BR-2.md
[BR-4]: BR-4.md
[BR-10]: BR-10.md
[KB-1]: KB-1.md
[R-PAY-6]: R-PAY-6.md
[R-PAY-7]: R-PAY-7.md
[R-PAY-11]: R-PAY-11.md
[R-PAY-12]: R-PAY-12.md
[R-POS-11]: R-POS-11.md
[R-POS-12]: R-POS-12.md
[R-POS-13]: R-POS-13.md
[R-POS-14]: R-POS-14.md
[KB-2]: KB-2.md
