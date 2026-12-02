# ProductNonGoal

What the product does not do, e.g. "No delivery to the guest's home". It is a statement, sourced by an Origin.

- extends: [Goal](Goal.md)

## Rules

### ProductNonGoal-BR-1: Nothing follows from a non-goal

Nothing is downstream of a ProductNonGoal: no item names it as an upstream.

- checked_by: tool
- violation: a requirement with `- upstreams: [NG-2]`
- fix: remove the link; an item that a non-goal rules out is rejected
