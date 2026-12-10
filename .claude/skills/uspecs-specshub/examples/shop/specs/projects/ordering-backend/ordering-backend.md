# ordering-backend

The backend of ordering at the table: it keeps the open tab of each table, sends its orders to the POS, and settles its bill through the payment provider.

- root: `code/backend/`
- stack: Go, net/http
- owner: Ordering team
- project_spec_rule_sets: shop
- code_rule_sets: security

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

```mermaid
flowchart TD
  guest(["Table guest"])
  server["Server"]
  tabs["Tabs"]
  payments["Payments"]
  posclient["POS client"]
  kitchen["Kitchen"]
  display(["Kitchen display"])
  pos["POS"]
  guest -->|orders, payments| server
  server -->|orders| tabs
  tabs -->|orders| posclient
  tabs -->|tickets| kitchen
  server -->|tickets, ready| display
  display -->|ready| server
  server -->|ready| kitchen
  server -->|shares| payments
  payments -->|paid lines| posclient
  posclient -->|orders, paid lines| pos
  pos -->|bill| posclient
```

## Issues

- [A refused charge is retried forever](issues/charge-no-dead-letter.md), [Payments](subsystems/payments.md)

## Exposes

- Ordering API, HTTP API, `cmd/server/main.go`: the tab and the bill of a table, for the QR app
- Kitchen API, HTTP API, `cmd/server/main.go`: the queue of the tickets and their readiness, for the kitchen display

## Uses

- POS (external): the orders and the bill of a table
- Payment provider (external): charges, and the webhooks of their results
