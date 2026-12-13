# A refused charge is retried forever

// TODO(Ordering team): stop after five refusals, and put the charge aside for the staff

- path: `payments/provider.go`
- subsystem: [Payments](../subsystems/payments.md)
- consequence: a charge that the provider keeps refusing is sent again on every webhook, and its share never closes

The provider sends a webhook for each attempt, and the provider client charges again on every `refused`, with no count of the attempts.
