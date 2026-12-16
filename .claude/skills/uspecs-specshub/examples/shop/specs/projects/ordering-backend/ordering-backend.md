# ordering-backend

The backend of ordering at the table: it keeps the open tab of each table, sends its orders to the POS, and settles its bill through the payment provider.

- root: `code/backend/`
- stack: Go, net/http
- owner: [library/OrderingTeam]
- part_owners:
  - [library/PaymentsTeam]
    - responsibility: how the bill of a table is settled, and what the payment provider charges
    - parts: [Payments]
- project_spec_rule_sets: shop

## Scope

The tools that generate its fixtures are no part of it.

```gitignore
!tools/
```

## Requires

- Go, `go`: builds and tests it, its version in `go.mod`

## Commands

- build: `go build ./...`
- run: `go run ./cmd/server`

## Checks

- `go vet ./...`: the mistakes that the compiler lets through; on `*.go`
- `go test ./...`: its tests; on `*.go`, `go.mod`

## Components

- Server, `cmd/server/`: wires the services and serves the ordering API and the kitchen API
- Tabs, `tabs/`: keeps the open tab of each table and its orders
- Kitchen, `kitchen/`: keeps the orders placed as tickets for the kitchen, and which are ready
- POS client, `pos/`: sends the orders to the POS and reads the bill of a table from it

## Subsystems

- [Payments](subsystems/payments.md), `payments/`: settles the bill of a table, its shares and its tip, through the payment provider

## Flows

The Server only wires the parts and routes each request of the two APIs to the part that handles it; only the POS client talks to the POS, and only [Payments](subsystems/payments.md) to the payment provider.

```mermaid
flowchart TD
  guest(["Table guest"])
  display(["Kitchen display"])
  server["Server"]
  tabs["Tabs"]
  kitchen["Kitchen"]
  payments["Payments"]
  posclient["POS client"]
  pos["POS"]
  psp["Payment provider"]
  guest -->|orders, shares| server
  display -->|the queue asked, ready| server
  server -->|orders, by route| tabs
  server -->|shares, by route| payments
  server -->|the queue asked, ready, by route| kitchen
  tabs -->|orders| posclient
  tabs -->|Ticket| kitchen
  kitchen -->|Ticket, oldest first| display
  payments -->|paid lines| posclient
  payments -->|charges| psp
  psp -->|their results, by webhook| payments
  posclient -->|orders, paid lines| pos
```

## Issues

- [A refused charge is retried forever](issues/charge-no-dead-letter.md), [Payments](subsystems/payments.md)

## Exposes

- Ordering API, HTTP API, `cmd/server/main.go`: the tab and the bill of a table, for the QR app
- Kitchen API, HTTP API, `cmd/server/main.go`: the queue of the tickets and their readiness, for the kitchen display

## Uses

- POS (external): the orders and the bill of a table
- Payment provider (external): charges, and the webhooks of their results

[library/OrderingTeam]: ../../library/origins/OrderingTeam.md
[library/PaymentsTeam]: ../../library/origins/PaymentsTeam.md
[Payments]: subsystems/payments.md
