# Payments

Settles the bill of a table: splits what is outstanding into shares, adds the tip, and charges each share through the payment provider.

- path: `payments/`

## Components

- Bill, `payments/bill.go`: the outstanding amount of a table, its shares, and their tips
- Provider, `payments/provider.go`: charges a share, and takes the webhook of its result

## Flows

Bill never talks to the payment provider: it asks Provider to charge a share, and Provider takes the result by a webhook, and charges a refused share again itself.

```mermaid
flowchart TD
  server["Server"]
  bill["Bill"]
  provider["Provider"]
  posclient["POS client"]
  psp["Payment provider"]
  server -->|shares, by route| bill
  bill -->|a share to charge| provider
  bill -->|paid lines| posclient
  provider -->|a charge| psp
  psp -->|its result, by webhook| provider
```
