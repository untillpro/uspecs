# Verification

A grouping of the [VerificationCases](VerificationCase.md) at product level by topic: the [Scenarios](Scenario.md) of ProductRequirements, in `.feature` files, and the [Reviews](Review.md). It is `verification/` at the root, the Reviews told by the prefix of their IDs, `RV-`; it can hold other Verifications, its topics, see [BR-25](../rules/BR-25.md), and it is neither a SpecificationItem nor traced.

A context has a `verification/` of its own, with the Scenarios of its use cases and no topics, see [Context](Context.md).

## Fields

| Field                         | Written | Meaning                                         |
| ----------------------------- | ------- | ----------------------------------------------- |
| `scenarios: Scenario*`        | folder  | The Scenarios of the topic, in `.feature` files |
| `reviews: Review*`            | folder  | The Reviews of the topic, `RV-1.md`             |
| `verification: Verification*` | folder  | The topics below it                             |
