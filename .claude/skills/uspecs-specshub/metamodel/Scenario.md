# Scenario

A Gherkin scenario in a [Feature](Feature.md), a `.feature` file, that tests behavior or a quantified NFR.

- extends: [VerificationCase](VerificationCase.md)

## Fields

| Field                           | Written | Meaning                                                                                                                                |
| ------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `id`                            | tags    | Its tag `@SC-`, e.g. `@SC-7`                                                                                                           |
| `upstreams`                     | tags    | The items it verifies, as tags                                                                                                         |
| `status`                        | tags    | Its tag `@proposed`, `@approved`, `@deferred`, or `@rejected`                                                                          |
| `progress: Progress` (optional) | tags    | Its flag, after its status: `@implemented`, once the code it needs and its tests are written, then `@verified`, as quality assurance saw it hold on the real product; none before |

## Rules

### Scenario-BR-1: Its tags are its ID, its status, its flag, and its upstreams

A Scenario carries exactly one `@SC-` tag, its ID, then its status, its flag, if any, and its upstreams as tags, e.g. `@SC-7 @approved @implemented @UC-12-2a @UC-12-R1`; an NFR Scenario also `@nfr`, and one that only a person can check also `@manual`, after its flag ([Scenario-BR-9](#scenario-br-9-a-new-test-that-checks-it-names-it)).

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

`@implemented` is set by whoever implements the Scenario, an engineer or the agent, as soon as the code it needs and its tests ([Scenario-BR-9](#scenario-br-9-a-new-test-that-checks-it-names-it)) are written, in every repository that it touches, though each side may be tested with a fake of the other; it waits for no commit, push, or merge. `uspecs.py check-code <hub>` runs once, after the flag, as it looks for the tests of what is flagged; what fails is put right, or the flag is taken off, before the change is committed, or, by a plan, whose flags are committed on their own, before any pull request is opened. One still `@proposed` is approved by the same step, without asking, `@proposed` to `@approved @implemented`, as whoever asked to implement it agreed to it, provided that what it verifies is approved ([SpecificationItem-BR-13](SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself)); a `@deferred` or `@rejected` one is not. Before it, what the Scenario verifies is compared with the code, and with its other Scenarios, and a behaviour that none of them checks gets a Scenario of its own. The plan of a change has a part for the flags, before its hub checks, see [Flags](../guides/code.md#flags). `@verified` takes its place, set by quality assurance, who saw the Scenario hold on the real product; it is in no plan of a change, and the agent sets it only when whoever saw it hold tells it to, never on its own.

- checked_by: agent
- violation: `@implemented` while the code of one of two repositories is not written; `@implemented` left while `uspecs.py check-code` fails; `@SC-8 @proposed` left as it is once its code and its tests are written; `@verified` set by the agent that wrote the code, as its tests pass
- fix: no flag until both are written, then `@implemented`; `@SC-8 @approved @implemented`; `@implemented`, and `@verified` by whoever checks it on the product

### Scenario-BR-9: A new test that checks it names it

A new test that checks a Scenario names it, `test:<product>:SC-<n>`: `test:`, which states that this is a test of it, and no mention; its product, by the name of its folder, as an ID is unique only in its product; and its ID; with a few plain words on what it checks, e.g. `test:shop:SC-26: the kitchen shows its active tickets`; in its name, or in a comment or a docstring at its start, whichever suits the language. A test of several Scenarios names each in full, e.g. `test:shop:SC-12, test:shop:SC-13: a payment that fails keeps the order open`; one that checks none, e.g. of a helper, names none. How it is written otherwise is free: comments with the Given, When, and Then of the Scenario are advised where they help the reader, and may be shortened or merged, and one parametrized test may check every row of a Scenario Outline.

Each Scenario that a branch newly flags, with a flag now, committed or not, and none where the branch left the default branch, is named by one test at least, new or old, in any repository of the hub; a Scenario flagged before, and one whose file was only moved, need none. One that only a person can check, e.g. how a page looks, is tagged `@manual`, and needs no test: whoever decides the Scenario decides that, never the agent on its own. `uspecs.py check-code <hub>` looks for the names in the hub and in its repositories in `.repos/`, but not in its specifications nor in Markdown. A mention with no `test:`, e.g. `// see shop:SC-26`, does not count. It reads text: that what it finds is a test, that it checks what the Scenario says, and that it passes, the review and the checks of the projects say.

- checked_by: tool, partly
- violation: `@SC-26 @approved @implemented` new on the branch, and no `test:shop:SC-26` in the code; a test named `SC-26: active tickets` or `shop:SC-26: active tickets`; `@manual` set by the agent, as the test is hard to write
- fix: `t.Run("test:shop:SC-26: the kitchen shows its active tickets", ...)`; the flag taken off until there is a test
