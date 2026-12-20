# ProductGoal

An outcome that the product commits to, e.g. "Guests order and pay without waiting for staff". It is a statement, sourced by an Origin, and derives the use cases and the Normative items that serve it, see [Tracing](TraceableItem.md#tracing): a use case names one, an item of [ProductNormative](ProductNormative.md) reaches one, and a BusinessRule may name one.

- extends: [Goal](Goal.md)

## Fields

| Field                          | Written | Meaning                                                                                                                                                                                                                                             |
| ------------------------------ | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `progress: Progress` (derived) | -       | From the use cases directly downstream of it, the Journeys, the deferred, and the rejected ones not counted: `implemented` when each is `implemented` or `verified`, `verified` when each is `verified`, and `partly` when one is, or is `partly` |
