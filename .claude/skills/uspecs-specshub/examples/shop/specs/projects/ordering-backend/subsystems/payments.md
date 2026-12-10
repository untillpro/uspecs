# Payments

Settles the bill of a table: splits what is outstanding into shares, adds the tip, and charges each share through the payment provider.

- path: `payments/`

## Components

- Bill, `payments/bill.go`: the outstanding amount of a table, its shares, and their tips
- Provider, `payments/provider.go`: charges a share, and takes the webhook of its result

## Flows

```mermaid
flowchart TD
  bill["Bill"]
  provider["Provider"]
  psp["Payment provider"]
  bill -->|charge| provider
  provider -->|charge| psp
  psp -->|webhook| provider
  provider -->|paid, refused| bill
```
