# UseCase

An actor's goal against the system, described as a set of paths. Each path is a sequence of steps that ends in one outcome, and the main success scenario ends in a result of value to the actor. A use case is a Behavior, not a Requirement. It has one home context, where its ActionSteps act, unless its ReferenceSteps reach several contexts, which makes it a Journey. It is verified and delivered path by path.

A write that breaks a field of a ModelElement or a business rule is refused, and nothing changes: a use case writes no extension for it, as the model says it already, and cites the rule at the step where it applies. Its extensions are what the model cannot say, such as a refusal by a grant, or a failure of a flow.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                        | Written | Meaning                                                                                                                                                                                                                                                |
| -------------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `applies_in: Scope+` (optional)              | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere. An extension may have its own, see [Path](Path.md)                                                                                                                  |
| `applies_when: Condition+` (optional)        | bullet  | The settings where it holds, conditions on fields that all hold, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when); none means whatever the settings. An extension may have its own, see [Path](Path.md) |
| `primary_actor: Role \| RoleGroup`           | bullet  | Who wants the goal; only this Role, a member of this RoleGroup, or a Role that specializes one of these, may perform the use case; what a restricted Role may do within it, the entity grants of an [AccessRule](AccessRule.md) say                           |
| `home_context: Context` (derived)            | -       | The context it is listed under; `none` for a Journey, which is listed under `journeys`. Its ActionSteps act in it                                                                                                                                      |
| `channels: Channel*`                         | bullet  | The channels of the product where its Roles act, where it shows something itself, or that its steps name, e.g. `Kiosk`, `TableQR`; none when it does none of these                                                                                     |
| `precondition`                               | bullet  | What must already be true                                                                                                                                                                                                                              |
| `success_guarantee`                          | bullet  | What holds after the main success scenario                                                                                                                                                                                                             |
| `minimal_guarantee`                          | bullet  | What holds after any path, including failures                                                                                                                                                                                                          |
| `paths: Path+`                               | section | The main success scenario plus extensions, see [Path](Path.md)                                                                                                                                                                                         |
| `requirements: UCRequirement*`               | section | "Shall" statements applying at the use case, a path or an action step, only within this use case                                                                                                                                                       |
| `progress: Progress` (optional)              | bullet  | How far it is. With Scenarios, never written: it follows from those of its paths, their steps, and its UCRequirements, the deferred and the rejected ones not counted, `implemented` when each of its paths has one and every one is `implemented` or `verified`, `verified` when every one is `verified`, and `partly` when one is so, but not so far; for a Journey, from the use cases its ReferenceSteps name likewise. With no Scenario, written by hand, for the whole of it: `implemented`, then `verified`, see [TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it) |

## Journey

A use case whose steps reach more than one context; it is listed under `journeys` of the [ProductSpecification](ProductSpecification.md), and its home context is `none`.

## Rules

### UseCase-BR-1: Its name is the goal of its primary actor

Its name is required: the goal of the primary actor, verb + object, e.g. "Process refund".

- checked_by: tool, partly
- violation: `# UC-12: Bill payment`
- fix: `# UC-12: Pay the bill`

### UseCase-BR-2: Its home context is that of the data it works on

It is listed under the context of the data it works on: what it creates or changes, or, if it changes nothing, what it shows. That is its home context, and its ActionSteps act in it. Where a parameterized use case that covers entities of several contexts belongs, such as `Manage the records of an <Entity>`, is not decided yet.

- checked_by: agent
- violation: "Pay the bill", which closes the Bill of `payments`, listed under `ordering`
- fix: move it to `contexts/payments/uc/`

### UseCase-BR-3: Its ID names no context

Its ID names no context, e.g. `UC-12`, so that it stays when the use case moves to another context.

- checked_by: agent
- violation: `UC-PAY-3`
- fix: `UC-3`

### UseCase-BR-4: A Journey reaches several contexts

A use case is listed under `journeys` exactly when its steps reach more than one context, counting a ReferenceStep by the home context of the use case it names; it is then a Journey, and its home context is `none`.

- checked_by: tool
- violation: a use case in `journeys/` whose ReferenceSteps all name use cases of `payments`
- fix: move it to `contexts/payments/uc/`

### UseCase-BR-5: A Journey has only ReferenceSteps

Every step of a Journey is a ReferenceStep.

- checked_by: tool
- violation: "System sends the order to the kitchen" in a Journey
- fix: a use case of the context that does it, named by a ReferenceStep

### UseCase-BR-6: Its primary actor is a Role with a goal, and the actor of one of its steps

The primary actor is a Role, or a RoleGroup, with a goal, and the actor of at least one of its steps: of an ActionStep, or as the derived actor of a ReferenceStep; a Role that specializes it, or the Role it specializes, counts, e.g. a Journey of the `KioskGuest` that names a use case of the `Guest`, and so does a member of a RoleGroup, or its group. An ExternalSystem or the System is never the primary actor.

- checked_by: tool
- violation: `- primary_actor: [`TableGuest`]` and no step of TableGuest
- fix: the step where the TableGuest acts, or the Role that does act

### UseCase-BR-7: The first step starts it

The first step is what starts it, such as "Guest asks for the bill", "System starts the daily report at 06:00", "POS closes the bill", or "System receives the paid order". A use case that starts at a set time starts with a step of the System; the schedule lives in the data or in a Normative item, not in a precondition.

- checked_by: agent
- violation: a use case whose first step is "System shows the bill", with nothing that asks for it
- fix: "TableGuest asks for the bill" first

### UseCase-BR-8: It has one main path, its extensions, and its requirements, and no other heading

It has one `## main` path, its extensions as `##` paths, and `## Requirements` with its UCRequirements as `###` items, and no other heading; it has no `## Rules`, since a rule is placed by what it is about, not by where it applies ([BusinessRule-BR-1](BusinessRule.md#businessrule-br-1-a-rule-about-one-element-alone-is-in-its-file-any-other-at-product-level)).

- checked_by: tool
- violation: a use case with two `## main`, or a `### Notes` heading
- fix: one `## main`; notes in the body of the use case, before its paths

### UseCase-BR-9: The wiring of a Journey is in the first steps of its use cases

The wiring between the contexts of a Journey lives in the first steps of the use cases it names, such as "System receives the paid order".

- checked_by: agent
- violation: a Journey that needs a step "System passes the order to fulfilment"
- fix: "System receives the placed order" as the first step of the use case of fulfilment

### UseCase-BR-10: An outcome that an ExternalSystem delivers is taken by the primary actor in the last step

When the primary actor only receives the outcome, the last step is the primary actor taking it from the ExternalSystem that delivered it, such as "Owner reads the daily report from the Mailer".

- checked_by: agent
- violation: a daily report whose last step is "System sends the report"
- fix: "Owner reads the daily report from the Mailer" as the last step

### UseCase-BR-11: Its channels are those where its Roles act, and those that its steps name

Its channels are the channels of the product where its Roles act, where it shows something itself, and those that its steps name, as the steps of ExternalSystems do, see [ActionStep-BR-7](ActionStep.md#actionstep-br-7-its-actors-are-one-of-the-combinations-allowed); it lists none when it does none of these, such as a use case where the staff act on the POS and the System only sets a state.

- checked_by: tool, partly
- violation: a use case where the staff bump the order on the POS and the System sets it `Ready`, with `- channels: [`PickupScreen`]`, where another use case shows it; a use case with the step "[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]", without `PaymentWebhook` in its channels
- fix: no `channels`; the use case of the pickup screen lists `PickupScreen`; `PaymentWebhook` in its channels

### UseCase-BR-12: It shows no state that another use case shows

A use case that sets a state of an entity does not also show it where another use case shows it: it ends with the state, and a Journey names the use cases that show it after it. It is a case of [BR-7](../rules/BR-7.md).

- checked_by: agent
- violation: "System sets the [`fulfilment/Order`] to `Ready`, and shows it so on the [`PickupScreen`]", next to the use case of the pickup screen
- fix: "System sets the [`fulfilment/Order`] to `Ready`"; a Journey names the use case of the pickup screen after it

### UseCase-BR-13: A Journey in the order of its states

In a Journey, a ReferenceStep whose use case needs a state in its precondition comes after a ReferenceStep whose use case sets it. The State flow of the overview lists, for each state, the use cases that set it and those whose precondition names it.

- checked_by: agent
- violation: a Journey that names "Get the ready notification", which needs the order `Ready`, before "Mark an order ready"
- fix: "Mark an order ready" first

### UseCase-BR-14: A success guarantee backed by its steps

Every state that its success guarantee names is set by an ActionStep of its main success scenario, as an outcome.

- checked_by: agent
- violation: "The [`Payment`] is `Succeeded`" in a use case whose main success scenario has no step with that outcome
- fix: the step that sets it, with `- outcomes: [`Payment`] `Succeeded``, or a success guarantee without it

### UseCase-BR-15: A state or a value is written with its element, linked

A word in backticks in its precondition, its success guarantee, or its minimal guarantee is a state, or a value of a field, of at least one Entity or ValueObject linked in that field: a value of the Enum or the Variation that the field links, one that it lists after `one of`, or `true` or `false` of a field of type `bool`, e.g. "A new [`ordering/Order`] of the type `TakeAway`". A condition on one field writes the field after its element, and its values after `is`, e.g. "[`Article`].available is `false`": the field is a field of that element, and each value one that the field holds. The same form writes every condition, in a step, where it holds too, in `applies_when`, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when), and, by its column, in a cell of a decision table, see [BusinessRule-BR-4](BusinessRule.md#businessrule-br-4-a-decision-table-that-computes-a-field-gives-it-in-its-column-):

- `is`, one value, or several joined by `or`, e.g. "[`Cart`].status is `Open` or `Placed`", and `is not`, every value but those
- `has` and `has no`, for a field of several values, the field itself, e.g. "[`QRCode`].features has `Payment`"
- `all of`, `any of`, or `none of` before a path through a collection, its fields after dots, e.g. "all of [`Bill`].lines.payment is `Paid`"

- checked_by: tool, partly
- violation: "The guest has the right order, and it is `Collected`"; "[`Article`].available is `no`"; "[`QRCode`].tips has `true`"; "[`Bill`].lines.payment is `Paid`"
- fix: "The guest has the right order, and the [`fulfilment/Order`] is `Collected`"; "[`Article`].available is `false`"; "[`QRCode`].tips is `true`"; "all of [`Bill`].lines.payment is `Paid`"

### UseCase-BR-16: Its Actors are granted its channels

When it lists channels, the Roles that its ActionSteps serve on our side, as their `service_consumer`, are among the actors of the channel grants of its channels, and the ExternalSystem of a step that names a channel is among the actors of the channel grants of that channel, see [ChannelGrant](ChannelGrant.md); a Role counts for the Roles that specialize it and for the Role it specializes, e.g. a step that serves the `Guest` fits a channel of the `KioskGuest`.

- checked_by: tool
- violation: a use case with `- channels: [`PickupScreen`]` whose step "System sets the [`fulfilment/Order`] to `Ready`" serves its primary actor, `VenueStaff`, who does not use the pickup screen; the step "[`POS`] reports the order through the [`PaymentWebhook`]", whose channel grants name [`PaymentProvider`] only
- fix: no `channels`, see [UseCase-BR-11](#usecase-br-11-its-channels-are-those-where-its-roles-act-and-those-that-its-steps-name); the channel the POS calls, or a channel grant of [`POS`] on the channel

### UseCase-BR-17: Its success guarantee links only its channels

Every channel that its success guarantee links is one of its channels.

- checked_by: tool
- violation: "The order is `Ready` on the [`PickupScreen`]" in a use case without `PickupScreen` in its channels
- fix: a success guarantee without the pickup screen, which the use case of the pickup screen shows

### UseCase-BR-18: The main path of a Journey reaches the goal that its name states

After the main success scenario of a Journey, its primary actor has reached the goal that its name states.

- checked_by: agent
- violation: a Journey "Order and pick up", whose last ReferenceStep is "Mark an order ready"
- fix: a ReferenceStep to "Collect the order" last

### UseCase-BR-19: Create, view, change, and delete in one use case

The goals to create, view, change, and delete the records of one Entity are one use case, named `Manage` and its records, e.g. "Manage the menu items", with a path for each: Larman's idiom for CRUD, the one exception to a use case per goal. One of these goals is a use case of its own when its flow is more than opening, changing, and saving a record, e.g. "Refund a payment", which a manager approves.

- checked_by: agent
- violation: "Add a menu item", "Edit a menu item", and "Delete a menu item", three use cases of one flow
- fix: "Manage the menu items", its main success scenario the change of an item, and an extension each for adding and deleting one

### UseCase-BR-20: It reaches a goal

```datalog
serves_goal(U) :- upstream(U, G), type(G, "ProductGoal").
serves_goal(U) :- upstream(U, R), type(R, "ProductRequirement"), linked(G, R), type(G, "ProductGoal").
error("UseCase-BR-20", U) :- type(U, "UseCase"), not serves_goal(U).
why("UseCase-BR-20", U, "it reaches no ProductGoal; name the goal it serves as an upstream, or a ProductRequirement that has one upstream of it", U) :- error("UseCase-BR-20", U).
```

Every use case, a Journey included, names as an upstream the ProductGoal it serves, or a ProductRequirement that has one upstream of it: the output that it delivers with other use cases, e.g. "Guest checkout" of "Pay as a guest" and "Track an order as a guest". A use case that delivers its output alone names the goal itself: no requirement is written only to stand between them, as it would repeat the title of the use case.

- checked_by: tool
- violation: "Prepare a ticket", with `[ProductManagement]` as its only upstream
- fix: the goal it serves, or the requirement it delivers, as an upstream, beside its source
