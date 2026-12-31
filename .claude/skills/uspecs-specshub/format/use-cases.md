# Format: Use cases and verification

The use cases, the scenarios that verify the items, and the open questions. See the [format](../format.md) for the other parts.

## Use cases

A use case file, `contexts/payments/uc/UC-12.md`:

```markdown
# UC-12: Pay the bill

- upstreams: [G-2]
- status: approved
- primary_actor: [`TableGuest`]
- channels: [`TableQR`]
- precondition: The guest's table has an open [`Bill`]
- success_guarantee: The [`Bill`] is paid and closed in the POS
- minimal_guarantee: No [`Payment`] is taken twice

## main

1. [`TableGuest`] asks for the [`Bill`]
2. System shows the [`Bill`] ([UC-12-R1])
3. [`TableGuest`] pays by card ([R-PAY-1], [R-PAY-2], [KB-4])
4. System sets the [`Bill`] to `Paid`, so it can't be paid again ([BR-3])
   - outcomes: [`Bill`] `Paid`

- ending: success

## 3a. Payment is declined ([R-PAY-4])

1. System shows why the [`Payment`] was declined

- ending: back
- back_to: 3

## Requirements

### UC-12-R1: Lines with their tips

The bill shows each line with its tip.

- upstreams: [R-POS-1]
- status: approved

[G-2]: ../../../goals/G-2.md
[`TableGuest`]: ../../../actors/TableGuest.md
[`TableQR`]: ../../../channels/TableQR.md
[`Bill`]: ../model/Bill.md
[`Payment`]: ../model/Payment.md
[UC-12-R1]: #uc-12-r1-lines-with-their-tips
[R-PAY-1]: ../../../normative/R-PAY-1.md
[R-PAY-2]: ../../../normative/R-PAY-2.md
[R-PAY-4]: ../../../normative/R-PAY-4.md
[KB-4]: ../../../knowledge/payment-provider/KB-4.md
[BR-3]: ../../../normative/BR-3.md
[R-POS-1]: ../../../normative/R-POS-1.md
```

- The fields of the use case follow its title; `home_context` and `progress` are derived
- No extension for a write that breaks a field of a ModelElement or a business rule: the System refuses it, and nothing changes, as the model says already, e.g. no "The name is missing" when `name` of the Entity has no mark; the step cites the rule where it applies ([UseCase](../metamodel/UseCase.md))
- Creating, viewing, changing, and deleting the records of one Entity is one use case, `Manage` and its records, e.g. "Manage the menu items", with a path for each, unless one of them has a flow of its own ([UseCase-BR-19](../metamodel/UseCase.md#usecase-br-19-create-view-change-and-delete-in-one-use-case)); over an entity group, its steps and outcomes link the group, e.g. `new [`MenuItems`]`
- Who may do what:
  - The primary actor is the Role that may perform the use case, with the Roles that specialize it; a use case that several Roles perform has a RoleGroup as its primary actor and as the actor of its steps, e.g. `FrontOfHouse` ([UseCase](../metamodel/UseCase.md), [RoleGroup](../metamodel/RoleGroup.md))
  - What a Role may do within it, the entity grants of an access rule say, once an entity grant names the Role: deny by default, each request of the Role covered by a grant; a default grant, over `all` or contexts, is cited nowhere, and a narrow grant, over entity groups, Entities, or fields, is cited at the requests it enables, a step of the actor whose operation is read from the answer of the System ([EntityGrant-BR-2](../metamodel/EntityGrant.md#entitygrant-br-2-a-request-is-covered-by-a-grant-and-cites-the-narrow-ones))
  - A permission granted to one person, such as to give refunds, is a value of a field of the Entity that their Role is kept as, e.g. `permissions*: [`Permission`]` of `staff/Waiter`; a narrow entity grant enables what it guards, with the condition in its `when`, e.g. ``- when: [`staff/Waiter`].permissions has `Refund` ``, and the default grant of the Role leaves it out, by `except` ([EntityGrant-BR-3](../metamodel/EntityGrant.md#entitygrant-br-3-no-grant-that-another-covers)); a refusal is an extension of the request
  - The scope of a Role, such as a venue, is in its description and in the Entities, e.g. "a waiter of a venue"; where the product keeps the data of a venue is technical design
- The steps are at the level of intent, alternating the request of the actor and the answer of the System, e.g. "[`Waiter`] selects a [`Table`]", not "requests the list" and "picks one", details of the user interface; a list has a step of its own only when it is restricted differently from opening a record
- `channels` is left out when the use case runs on no channel: its Roles act only on ExternalSystems, no ExternalSystem calls the product in it, and it shows nothing itself ([UseCase-BR-11](../metamodel/UseCase.md#usecase-br-11-its-channels-are-those-where-its-roles-act-and-those-that-its-steps-name))
- A state in the precondition or the guarantees is in backticks, with its Entity linked in the same field, e.g. "The [`Bill`] is `Paid`", and so is a value of one of the fields of an Entity or a ValueObject, e.g. "A new [`ordering/Order`] of the type `TakeAway`"; a condition on one field writes the field after its element, and its values after `is`, e.g. "[`Article`].available is `false`", in the precondition, the guarantees, a step, or the description of any item, where the heading of an extension says it in words; `is not` for every value but those, `has` and `has no` for a field of several values, e.g. "[`QRCode`].features has no `Payment`", and `all of`, `any of`, or `none of` before a path through a collection, e.g. "all of [`Bill`].lines.payment is `Paid`" ([UseCase-BR-15](../metamodel/UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked))
- Each path is a `##` heading ([UseCase-BR-8](../metamodel/UseCase.md#usecase-br-8-it-has-one-main-path-its-extensions-and-its-requirements-and-no-other-heading), [Path-BR-1](../metamodel/Path.md#path-br-1-its-heading-is-main-or-the-label-and-the-condition-of-an-extension)):
  - `## main` for the main success scenario
  - `## <label>. <condition>` for an extension, with Cockburn's label: the step it is anchored at, then a letter, e.g. `## 3a. Payment is declined`
  - `## *a. <condition>` for an extension that can happen at any step, e.g. `## *a. Guest is inactive`; its steps are `*a1`, `*a2`, and its ID is `UC-12-*a`
  - The label of an extension anchored at a range of steps is not decided yet
- The upstreams of a path follow its heading, in parentheses
- The steps are a numbered list, from 1 in every path ([Path-BR-3](../metamodel/Path.md#path-br-3-it-has-at-least-one-step-numbered-from-1)). The label of a step is its number in the main success scenario, e.g. `3`, and the label of its extension then its number in an extension, e.g. `3a1`
- An ActionStep is one sentence: its actor, a linked Actor or `System`, then what it does ([ActionStep-BR-1](../metamodel/ActionStep.md#actionstep-br-1-it-is-one-actor-doing-one-thing), [ActionStep-BR-2](../metamodel/ActionStep.md#actionstep-br-2-it-starts-with-its-actor)). Its upstreams follow at the end, in parentheses: Normative items at product level, or UCRequirements of this use case
  - The System is written `System`, with no link; a step of an ExternalSystem names the channel of the product that it calls, and never the System, e.g. "[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]"; what an ExternalSystem returns to the System is part of the step of the System, e.g. "System reads the catalog from the [`POS`]" ([ActionStep-BR-7](../metamodel/ActionStep.md#actionstep-br-7-its-actors-are-one-of-the-combinations-allowed))
  - An ActionStep that writes Entities has `- outcomes:` as a sub-bullet, indented under it: the Entities it writes, separated by commas, each a link and, when it moves into a state, the state in backticks, e.g. `- outcomes: [`Bill`] `Paid`` ([ActionStep-BR-10](../metamodel/ActionStep.md#actionstep-br-10-its-outcomes-are-what-it-writes), [Outcome-BR-1](../metamodel/Outcome.md#outcome-br-1-an-outcome-is-new-or-deleted-an-entity-its-fields-and-its-state-in-that-order))
  - An outcome may name the fields it writes, after the link and before the state: one after a dot, two or more in parentheses after a dot, e.g. `- outcomes: [`Bill`].tip`, `- outcomes: [`Bill`].(lines, guests) `Open``; the fields that the step sets, never those `computed by` a rule, such as a total; of an Entity with two lifecycles, the field of the one it moves, e.g. `- outcomes: [`Order`].payment `Paid``; with none, the sentence of the step says which fields change ([Outcome-BR-1](../metamodel/Outcome.md#outcome-br-1-an-outcome-is-new-or-deleted-an-entity-its-fields-and-its-state-in-that-order), [Outcome-BR-4](../metamodel/Outcome.md#outcome-br-4-its-fields-are-fields-of-its-entity))
  - An ActionStep that happens on some of the channels of its use case only has `- channels:` as a sub-bullet, beside `- outcomes:`, if any: those channels, links separated by commas, e.g. ``- channels: [`Kiosk`]``; a step with none happens on all of them ([ActionStep-BR-12](../metamodel/ActionStep.md#actionstep-br-12-its-channels-are-channels-of-its-use-case))
  - An outcome that creates its Entity has `new` before the link, and one that deletes it `deleted`, with no fields and no state, e.g. `- outcomes: new [`Bill`] `Open``, `- outcomes: deleted [`Voucher`]`; one that moves into a state that no transition enters and no rule gives creates its Entity ([Outcome-BR-5](../metamodel/Outcome.md#outcome-br-5-it-is-new-when-it-creates-its-entity-and-deleted-with-no-fields-and-no-state))
- A ReferenceStep is the link to the use case it names, then that use case's name, e.g. `2. [UC-7] Place the order` ([ReferenceStep-BR-1](../metamodel/ReferenceStep.md#referencestep-br-1-it-names-a-use-case-by-its-name))
- After the steps of a path, `- ending:` with `success`, `fail`, or `back`; with `back`, `- back_to:` the label of a step of the main success scenario ([Path-BR-4](../metamodel/Path.md#path-br-4-it-ends-with-ending-and-back-with-back_to))
- `## Requirements` holds the UCRequirements, each a `###` item; a use case has no `## Rules` ([UseCase-BR-8](../metamodel/UseCase.md#usecase-br-8-it-has-one-main-path-its-extensions-and-its-requirements-and-no-other-heading))
- A Journey, in `journeys/`, is written the same way, with ReferenceSteps only ([UseCase-BR-5](../metamodel/UseCase.md#usecase-br-5-a-journey-has-only-referencesteps))
- An extension that runs in some variants only has `- applies_in:` before its `- ending:`, and its heading names them in words, since a heading holds no links but its upstreams, e.g. `## 4b. In Austria, with a fiscal device, the payment is signed ([BR-13])`, see [Variations](model.md#variations)

## Scenarios

- A [Feature](../metamodel/Feature.md) is a Gherkin `.feature` file, in `verification/` of the product for the Scenarios of ProductRequirements, or of the context of the use cases it verifies, a row of the index of its folder. Each Scenario is tagged with its ID, its status, and its upstreams, e.g. `@SC-7 @approved @UC-12-3a @R-PAY-4`, and an NFR Scenario also with `@nfr` ([Scenario-BR-1](../metamodel/Scenario.md#scenario-br-1-its-tags-are-its-id-its-status-its-flag-and-its-upstreams))
- A Scenario is flagged once it is built, by a tag after its status, and approved with it when it is still proposed: `@implemented`, set by whoever implements it, then `@verified` in its place, set by quality assurance, e.g. `@SC-7 @approved @implemented @UC-12-3a @R-PAY-4` ([Scenario-BR-7](../metamodel/Scenario.md#scenario-br-7-it-has-one-flag-at-most-and-only-while-it-is-approved), [Scenario-BR-8](../metamodel/Scenario.md#scenario-br-8-whoever-implements-it-flags-it-implemented-and-quality-assurance-verified)). A use case and a goal are never flagged: their `progress` follows from their Scenarios ([UseCase](../metamodel/UseCase.md), [ProductGoal](../metamodel/ProductGoal.md))
- A Scenario that only a person can check, e.g. how a page looks, is also tagged `@manual`, after its flag, if any, e.g. `@SC-9 @approved @implemented @manual @UC-12-R4`; every other one that is newly flagged is named by a test, `test:<product>:SC-<n>` ([Scenario-BR-9](../metamodel/Scenario.md#scenario-br-9-a-new-test-that-checks-it-names-it))
- A path that is not built for now, while the rest of its use case is, has a Scenario tagged `@deferred`, so that the use case can be implemented without it
- How the file of a Feature is named is not decided yet; the example names it after the use case its Scenarios verify, e.g. `UC-12.feature`

```gherkin
@SC-7 @approved @UC-12-3a @R-PAY-4
Scenario: A declined payment can be retried
  Given a table guest is paying an open bill by card
  When the payment is declined
  Then the guest sees why, and can pay again
```

## Open questions

- A question that is not answered yet is an [open question](../glossary.md#open-question), a GitHub alert at the top level of the item whose text its answer would change, after the section it is about, as GitHub draws no alert in a list; its ID, of the series `Q` of the product, reserved by `uspecs.py reserve <product> Q`, and the question on its first line ([BR-1](../rules/BR-1.md)):

  ```markdown
  > [!WARNING]
  > **Q-2**: how is the tip of a table split between its waiters?
  > - owner: [ProductManagement]
  > - kind: ambiguity
  > - severity: medium
  > - quote: "The tip of a table is split between the waiters who served it"
  > - problem: it can be read in several ways:
  >   - evenly, each waiter gets the same share
  >   - by the lines that each waiter served
  >   - …
  > - proposed: by the lines, as the POS knows who served each line
  ```

- Its fields: `owner`, the Stakeholder who answers it, linked as any Stakeholder is; `kind`, the kind of the [semantic problem](../glossary.md#semantic-problem), `contradiction`, `ambiguity`, `vagueness`, or `gap`; `severity`, `high`, `medium`, or `low`, which questions are answered first, with `[!CAUTION]` for `high` and `[!WARNING]` for the others; `quote`, what the specification says, verbatim, two statements for a contradiction, each with its item, `[BR-4]: "…"`, and a step or a field named first, `step 4a1, "…"`; `problem`, what is wrong with it, the readings of an ambiguity a sub-list of two or more, its last item `…` when more are possible; and `proposed`, the proposed answer, if any ([BR-2](../rules/BR-2.md), [BR-23](../rules/BR-23.md))
- An approved item has none, so that nothing is built from an item with an open question, whatever its severity ([SpecificationItem-BR-12](../metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question))
- A question for someone outside, such as a vendor, is asked through a Stakeholder, `**Q-9**: ask the payment provider: can a payment be retried after a timeout?` ([BR-23](../rules/BR-23.md))
- Once the question is decided, the answer is written into the text of the item, and the question becomes a decision, `[!NOTE]`, under the same ID, with `decided_by`, a Stakeholder, or `agent` when an agent took the answer from the sources, `derived_from`, those sources, required with `agent`, `decided_on`, and `decision` in place of its other fields, see [BR-3](../rules/BR-3.md) and [the skill](../guides/open-questions.md):

  ```markdown
  > [!NOTE]
  > **Q-5**: is a payment declined written back to the bill in the POS?
  > - decided_by: [ProductManagement]
  > - decided_on: 2026-12-20
  > - decision: no, only a payment that succeeds, so that the POS holds no payment that failed
  ```

  ```markdown
  > [!NOTE]
  > **Q-6**: for how long is the next order of a table refused?
  > - decided_by: agent
  > - derived_from:
  >   - [app order.py:12](https://github.com/example/app/blob/0123456789abcdef0123456789abcdef01234567/src/order.py#L12)
  > - decided_on: 2026-12-20
  > - decision: 10 seconds after the one before
  ```
