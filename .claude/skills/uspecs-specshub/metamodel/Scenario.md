# Scenario

A Gherkin scenario in a [Feature](Feature.md), a `.feature` file, that tests behavior or a quantified NFR.

- extends: [VerificationCase](VerificationCase.md)

## Fields

| Field                           | Written | Meaning                                                                                                                                |
| ------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `id`                            | tags    | Its tag `@SC-`, e.g. `@SC-7`                                                                                                           |
| `upstreams`                     | tags    | The items it verifies, as tags                                                                                                         |
| `status`                        | tags    | Its tag `@proposed`, `@approved`, `@deferred`, or `@rejected`                                                                          |
| `progress: Progress` (optional) | tags    | Its flag, after its status: `@implemented`, once the code it needs is written and its checks pass, then `@verified`, as quality assurance saw it hold on the real product; none before |

## Rules

### Scenario-BR-1: Its tags are its ID, its status, its flag, and its upstreams

A Scenario carries exactly one `@SC-` tag, its ID, then its status, its flag, if any, and its upstreams as tags, e.g. `@SC-7 @approved @implemented @UC-12-2a @UC-12-R1`; an NFR Scenario also `@nfr`.

- checked_by: tool
- violation: a Scenario tagged `@UC-12-2a` only, or `@SC-7 @SC-8`
- fix: `@SC-7 @proposed @UC-12-2a`

### Scenario-BR-2: A Scenario of a path runs the whole path, and checks its outcome

A Scenario downstream of a Path runs the whole path, and checks its outcome: the success guarantee of the main success scenario, or the ending of an extension.

- checked_by: agent
- violation: a Scenario of UC-12-main that stops after the payment, before the bill is closed
- fix: run it to the end, and check that the bill is paid and closed

### Scenario-BR-3: A Scenario of an action step is the state before it, the step, and its outcome

A Scenario downstream of an ActionStep has: Given the state before it, When the actor's step, Then the outcome of the system's step.

- checked_by: agent
- violation: a Scenario of UC-12-3 whose When is the payment and whose Then is the next payment
- fix: Then the outcome of the system's step that follows the payment

### Scenario-BR-4: A Scenario of a product-level Feature is downstream of ProductRequirements only

```datalog
error("Scenario-BR-4", S) :- product_level(S), upstream(S, U), type(U, "TraceableItem"), not type(U, "ProductRequirement").
why("Scenario-BR-4", S, "{} is no ProductRequirement, and a Scenario of a product-level Feature is downstream of ProductRequirements only", U) :- product_level(S), upstream(S, U), type(U, "TraceableItem"), not type(U, "ProductRequirement").
```

- checked_by: tool
- violation: `@SC-3 @UC-12-main` in `verification/` of the ProductSpecification
- fix: move the Scenario to `verification/` of the context of UC-12

### Scenario-BR-5: An NFR Scenario is tagged `@nfr`, and checks a measure against a threshold

An NFR Scenario is tagged `@nfr`, and has: Given the environment (load, configuration, data volume); When the stimulus (action and volume); Then a measure with a statistic and a threshold, e.g. p95 ≤ 2 s.

- checked_by: agent
- violation: `@nfr` with "Then the page is fast"
- fix: "Then p95 of the page load is at most 2 s"

### Scenario-BR-6: It has exactly one `When`

A Scenario has exactly one `When`: the actions of the actor are `And` under it, and its checks come after it, `Then` and `And`; a check on the way, between two actions, is a Scenario of its own, of the step whose outcome it checks ([Scenario-BR-3](#scenario-br-3-a-scenario-of-an-action-step-is-the-state-before-it-the-step-and-its-outcome)).

- checked_by: tool
- violation: "When the guest opens the menu, Then the guest sees the prices, When the guest adds a coffee, Then the cart has 1 line"
- fix: "When the guest opens the menu, And adds a coffee, Then the cart has 1 line", and the prices of the menu in a Scenario of the step that shows them

### Scenario-BR-7: It has one flag at most, and only while it is approved

A Scenario has one flag at most, `@implemented` or `@verified`, the second in place of the first, and only while it is `@approved`, so once its use case is ([SpecificationItem-BR-13](SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself)). No other item is flagged: how far a use case or a goal is follows from its Scenarios.

- checked_by: tool
- violation: `@SC-7 @approved @implemented @verified @UC-12-2a`; `@SC-8 @proposed @implemented @UC-12-3a`
- fix: `@SC-7 @approved @verified @UC-12-2a`; UC-12 and SC-8 approved first

### Scenario-BR-8: Whoever implements it flags it `@implemented`, and quality assurance `@verified`

`@implemented` is set by whoever implements the Scenario, an engineer or the agent, as soon as the code it needs is written, in every repository that it touches, and its checks pass, though each side may be tested with a fake of the other; it waits for no commit, push, or merge. One still `@proposed` is approved by the same step, without asking, `@proposed` to `@approved @implemented`, as whoever asked to implement it agreed to it, provided that what it verifies is approved ([SpecificationItem-BR-13](SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself)); a `@deferred` or `@rejected` one is not. Before it, what the Scenario verifies is compared with the code, and with its other Scenarios, and a behaviour that none of them checks gets a Scenario of its own. It is the last step of the plan of the change that implements it, see [Project](../guides/develop.md#while-working). `@verified` takes its place, set by quality assurance, who saw the Scenario hold on the real product; it is in no plan of a change, and the agent sets it only when whoever saw it hold tells it to, never on its own.

- checked_by: agent
- violation: `@implemented` while the code of one of two repositories is not written; `@SC-8 @proposed` left as it is once its code is written and its checks pass; `@verified` set by the agent that wrote the code, as its tests pass
- fix: no flag until both are written, then `@implemented`; `@SC-8 @approved @implemented`; `@implemented`, and `@verified` by whoever checks it on the product
