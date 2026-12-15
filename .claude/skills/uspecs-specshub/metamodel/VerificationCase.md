# VerificationCase

The means of [verification](../glossary.md#verification); its result is a `Verdict`, `pass` or `fail`. The subject of a Scenario is a Context or the ProductSpecification; the subject of a Review is the ProductSpecification. Of the four methods of verification of ISO 29148 and Wiegers, it is one of two types:

- [Scenario](Scenario.md): the method test, in Gherkin; tests behavior and quantified NFRs
- [Review](Review.md): one of the three other methods, inspection, analysis, or demonstration, its `method`, as the three leave the same record: requirements on the architecture or on the UI and UX, and what can't be executed, such as usability, wording, or compliance text

A Scenario passes when it runs to the end against the current version of the product and every `Then` holds; a pending, skipped, or failing Scenario does not pass. Its flag `@verified` records that it passed, see [Scenario-BR-8](Scenario.md#scenario-br-8-who-flags-it); a change to the Scenario, or to what it verifies, after that makes its flag stale, which `uspecs.py stale` lists. A Review passes when its reviewer accepts the item, recorded with the date and the version reviewed; a change to the item after that makes the Review stale, and it no longer passes.

- extends: [TraceableItem](TraceableItem.md)

## Rules

### VerificationCase-BR-1: An ID independent of its upstreams

Its ID does not depend on its upstreams.

- checked_by: agent
- violation: `SC-UC-12-2a` for a Scenario of UC-12-2a
- fix: `SC-7`, tagged `@UC-12-2a`
