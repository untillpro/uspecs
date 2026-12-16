# kitchen-web

The web app of the kitchen screen: it polls the queue of the tickets from the ordering backend, and marks a ticket ready.

- root: `code/kitchen/`
- stack: TypeScript
- owner: [library/OrderingTeam]
- project_spec_rule_sets: shop

## Requires

- Node.js, `npm`: builds it, its version in `package.json`

## Commands

- build: `npm run build`

## Components

- Queue, `src/queue.ts`: polls the queue of the tickets, and keeps the last one when the backend can't be reached
- Screen, `src/main.ts`: draws the queue, and marks a ticket ready on a touch

## Subsystems

## Flows

Screen never calls the backend: Queue alone does, and Screen draws what Queue returns, every five seconds and after a ticket is marked ready.

```mermaid
flowchart TD
  cook(["Cook"])
  screen["Screen"]
  queue["Queue"]
  backend["ordering-backend"]
  cook -->|a touch on a ticket| screen
  screen -->|a refresh asked, an order ready| queue
  queue -->|the tickets asked, an order ready, by HTTP| backend
  backend -->|Ticket, oldest first| queue
  queue -->|Ticket, the last when stale| screen
```

## Issues

## Uses

- [ordering-backend](../ordering-backend/ordering-backend.md): the Kitchen API, the queue of the tickets and their readiness

[library/OrderingTeam]: ../../library/origins/OrderingTeam.md
