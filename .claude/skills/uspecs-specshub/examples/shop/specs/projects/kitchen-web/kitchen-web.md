# kitchen-web

The web app of the kitchen screen: it polls the queue of the tickets from the ordering backend, and marks a ticket ready.

- root: `code/kitchen/`
- stack: TypeScript
- owner: Ordering team
- project_spec_rule_sets: shop
- code_rule_sets: security

## Requires

- Node.js, `npm`: builds it, its version in `package.json`

## Commands

- build: `npm run build`

## Components

- Queue, `src/queue.ts`: polls the queue of the tickets, and keeps the last one when the backend can't be reached
- Screen, `src/main.ts`: draws the queue, and marks a ticket ready on a touch

## Subsystems

## Issues

## Uses

- [ordering-backend](../ordering-backend/ordering-backend.md): the Kitchen API, the queue of the tickets and their readiness
