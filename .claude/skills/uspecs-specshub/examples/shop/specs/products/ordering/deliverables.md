# Deliverables

## Overview

Ordering runs on one server app, `ordering-server`: the guest orders and pays from the QR app on their own phone, or fills a cart at the kiosk, which both call it; it sends the orders and the paid lines to the POS of the venue, which prints and keeps the bill, and charges the shares through the payment provider.

## Ordering

The orders of a table, from the guest to the POS.

```mermaid
flowchart TD
  guest(["TableGuest"]):::business
  server["ordering-server"]:::application
  pos["POS"]:::external
  guest -->|orders| server
  server -->|orders| pos
  pos -->|bill| server
  classDef business fill:#FFFFB5,color:#333
  classDef application fill:#B5FFFF,color:#333
  classDef external fill:#B5FFFF,color:#333,stroke-dasharray:5 5
```

## Payment

The bill of a table, paid in shares, with tips.

```mermaid
flowchart TD
  guest(["TableGuest"]):::business
  server["ordering-server"]:::application
  psp["PaymentProvider"]:::external
  pos["POS"]:::external
  guest -->|shares, tips| server
  server -->|charges| psp
  psp -->|results| server
  server -->|paid lines| pos
  classDef business fill:#FFFFB5,color:#333
  classDef application fill:#B5FFFF,color:#333
  classDef external fill:#B5FFFF,color:#333,stroke-dasharray:5 5
```

## Deliverables

- [ordering-server](../../deliverables/ordering-server.md): takes the orders and the payments of the tables, and the carts of the kiosk; channels: Kiosk, TableQR, PaymentWebhook
