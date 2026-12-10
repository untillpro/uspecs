# Ticket

An order placed at a table, as the kitchen prepares it.

- status: approved
- type: Entity
- identity: the POS order number of the order
- fields:
  - table: string(20), the table the order came from
  - placed_at: datetime, when the guest placed the order
  - lines+: string(100), the articles to prepare, with their options and quantities
  - status: [`TicketStatus`]
- transitions of status:
  - Queued -> Ready: the cook marks the ticket ready

[`TicketStatus`]: TicketStatus.md
