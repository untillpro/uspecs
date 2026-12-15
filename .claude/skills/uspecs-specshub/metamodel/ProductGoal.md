# ProductGoal

An outcome that the product commits to, e.g. "Guests order and pay without waiting for staff". It is a statement, sourced by an Origin, and derives ProductRequirements and use cases, see [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing).

- extends: [Goal](Goal.md)

## Fields

| Field                          | Written | Meaning                                                                                                                                                                                                                                             |
| ------------------------------ | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `progress: Progress` (derived) | -       | From the use cases directly downstream of it, the Journeys, the deferred, and the rejected ones not counted: `implemented` when each is `implemented` or `verified`, `verified` when each is `verified`, and `partly` when one is, or is `partly` |
