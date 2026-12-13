# Queue

Where the cook sees the tickets to prepare, the oldest first, and marks the oldest ready.

- upstreams: [ProductManagement]
- status: proposed
- supports: [UC-KIT-1-1], [UC-KIT-1-3]

## Drawing

```html
<kit-frame time="19:42">
  <kit-tickets tickets="4 | 6 min | 2 flat white, 1 croissant; 7 | 2 min | 1 orange juice"></kit-tickets>
  <primary-button label="Table 4 ready"></primary-button>
</kit-frame>
```

## Parts

- [`KitchenScreen/Tickets`]: the queue, the oldest at the left, [UC-KIT-1-1]; shows [`Ticket`].(table, placed_at, lines)
- [`shop/PrimaryButton`]: marks the oldest ticket ready, [UC-KIT-1-3]

[ProductManagement]: ../../../../origins/ProductManagement.md
[UC-KIT-1-1]: ../../../../contexts/kitchen/uc/UC-KIT-1.md
[UC-KIT-1-3]: ../../../../contexts/kitchen/uc/UC-KIT-1.md
[`Ticket`]: ../../../../contexts/kitchen/model/Ticket.md
