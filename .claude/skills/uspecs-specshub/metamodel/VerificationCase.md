# VerificationCase

The means of [verification](../glossary.md#verification) that is an item of its own: a [Scenario](Scenario.md), the method test of ISO 29148 and Wiegers, in Gherkin, which tests behavior and quantified NFRs; its subject is a Context or the ProductSpecification. It is a group of one type: the three other methods, inspection, analysis, and demonstration, leave no item, as an item that no Scenario verifies writes how far it is itself, its `progress`, and who checked it, when, and how is in the commit that writes it ([TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it)).

A Scenario passes when it runs to the end against the current version of the product and every `Then` holds; a pending, skipped, or failing Scenario does not pass. Its flag `@verified` records that it passed, see [Scenario-BR-8](Scenario.md#scenario-br-8-whoever-implements-it-flags-it-implemented-and-quality-assurance-verified); a change to the Scenario, or to what it verifies, after that makes its flag stale, which `uspecs.py stale` lists, as it lists an item that changed since it wrote its `progress`.

- extends: [TraceableItem](TraceableItem.md)

## Rules

### VerificationCase-BR-1: Its ID does not depend on its upstreams

Its ID does not depend on its upstreams.

- checked_by: agent
- violation: `SC-UC-12-2a` for a Scenario of UC-12-2a
- fix: `SC-7`, tagged `@UC-12-2a`
