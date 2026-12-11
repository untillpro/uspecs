# Deliverables

## Overview

The kitchen runs on two deliverables: `kitchen-display`, a web app on the screen of the kitchen, and `ordering-server`, the server that [ordering](../ordering/deliverables.md) runs on too. The orders that the guests place reach the server, which keeps them as tickets; the display shows them to the cook, and tells the server which are ready. Neither product owns the server: each lists it here, and its file names neither.

## Preparing

The tickets of the orders, from the server to the cook and back.

```mermaid
flowchart TD
  cook(["Cook"]):::business
  display["kitchen-display"]:::application
  server["ordering-server"]:::application
  server -->|tickets| display
  display -->|queue| cook
  cook -->|ready| display
  display -->|ready| server
  classDef business fill:#FFFFB5,color:#333
  classDef application fill:#B5FFFF,color:#333
```

## Deliverables

- [kitchen-display](../../deliverables/kitchen-display.md): shows the queue of the tickets to the cook, and takes which are ready; channels: KitchenScreen
- [ordering-server](../../deliverables/ordering-server.md): keeps the orders placed at the tables as tickets, and which are ready
