# ProductNonGoal

What the product does not do, e.g. "No delivery to the guest's home". It is a statement, sourced by an Origin.

- extends: [Goal](Goal.md)

## Rules

### ProductNonGoal-BR-1: Nothing follows from a non-goal

```datalog
error("ProductNonGoal-BR-1", X) :- upstream(X, N), type(N, "ProductNonGoal").
why("ProductNonGoal-BR-1", X, "{} is a ProductNonGoal, and nothing is downstream of one", N) :- upstream(X, N), type(N, "ProductNonGoal").
```

- checked_by: tool
- violation: a requirement with `- upstreams: [NG-2]`
- fix: remove the link; an item that a non-goal rules out is rejected
