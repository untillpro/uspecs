# UC-KIT-1: Prepare a ticket

- upstreams:
  - [G-1]
  - [ProductManagement]
- status: approved
- primary_actor: [`Cook`]
- channels: [`KitchenScreen`]
- precondition: A guest has placed an order at a table
- success_guarantee: The [`Ticket`] of the order is `Ready`
- minimal_guarantee: A [`Ticket`] stays in the queue until the cook marks it ready

## main

1. System shows the queue of the [`Ticket`]s that are `Queued`, the oldest first ([UC-KIT-1-R1])
2. [`Cook`] prepares the oldest [`Ticket`]
3. [`Cook`] marks the [`Ticket`] ready
   - outcomes: [`Ticket`] `Ready`
4. System takes the [`Ticket`] off the queue

- ending: success

## 1a. The server can't be reached

1. System shows the last queue it had, and that it is not up to date

- ending: fail

## Requirements

### UC-KIT-1-R1: Oldest first

The queue shows the tickets in the order their orders were placed, so that no table waits longer than the ones after it.

- upstreams:
  - [ProductManagement]
- status: approved

[UC-KIT-1.feature](../verification/UC-KIT-1.feature) tests it with two orders placed one after the other.

[G-1]: ../../../goals/G-1.md
[ProductManagement]: ../../../origins/ProductManagement.md
[`Cook`]: ../../../actors/Cook.md
[`KitchenScreen`]: ../../../channels/KitchenScreen.md
[`Ticket`]: ../model/Ticket.md
[UC-KIT-1-R1]: #uc-kit-1-r1-oldest-first
