# Payments

## Rules

### CR-1: A charge carries an idempotency key

The payment provider may receive a charge twice when its answer is lost, so each charge carries the key of its share, and a second charge with the same key is answered with the first result.

- status: approved
- when: adding or changing a call of the payment provider
- violation: a charge sent with no `Idempotency-Key` header
- fix: the ID of the share as its `Idempotency-Key`
