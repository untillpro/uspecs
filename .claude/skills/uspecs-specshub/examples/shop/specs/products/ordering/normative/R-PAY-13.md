# R-PAY-13: Tip shared by the waiters

The tip of a table is split between the waiters who served it.

- upstreams: [G-5], [ProductManagement]
- status: deferred

Left for a later version: the [`POS`] takes the tip of a payment as one amount today, see [R-POS-14].

> [!WARNING]
> **Q-2**: how is the tip of a table split between its waiters?
> - owner: [ProductManagement]
> - kind: ambiguity
> - severity: medium
> - quote: "The tip of a table is split between the waiters who served it"
> - problem: it can be read in several ways:
>   - evenly, each waiter gets the same share
>   - by the lines that each waiter served
>   - by the time that each waiter served the table
>   - …
> - proposed: by the lines, as the POS knows who served each line

[G-5]: ../goals/G-5.md
[ProductManagement]: ../origins/ProductManagement.md
[`POS`]: ../actors/POS.md
[R-POS-14]: R-POS-14.md
