# ActionStep

One actor doing one thing, written as one sentence. It is what Cockburn calls an action step. The Actors and the Contexts it links decide who provides the service of the step and who consumes it, see [ActionStep-BR-7](#actionstep-br-7-its-actors-are-one-of-the-combinations-allowed); our side is always a Context: the home context of its use case, or a Context the step names.

- extends: [Step](Step.md)

## Fields

| Field                                                            | Written    | Meaning                                                                                                                        |
| ---------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `upstreams`                                                      | step       | The Normative items and the Knowledge that apply at it, in parentheses at the end of the step                                  |
| `actor: Actor`                                                   | step       | A Role, a RoleGroup, an ExternalSystem, or the System                                                                          |
| `action`                                                         | step       | What the actor does                                                                                                            |
| `outcomes: Outcome*`                                             | sub-bullet | The Entities of the product that it writes, under the step, see [Outcome](Outcome.md)                                          |
| `channels: Channel*`                                             | sub-bullet | The channels it happens on, under the step, when they are not all those of its use case; none means all of them, see [ActionStep-BR-12](#actionstep-br-12-its-channels-are-channels-of-its-use-case) |
| `service_provider: Context \| ExternalSystem` (derived)          | -          | Who provides the service of the step, from its combination of actors; `none` when the step happens outside the product         |
| `service_consumer: Role \| ExternalSystem \| Context` (derived)  | -          | Who consumes it, from its combination of actors; `none` when the step happens outside the product                              |
| `reads: ModelElement*` (derived)                                 | -          | The ModelElements it links that are not its outcomes; a read from another context is allowed                                   |

## Rules

### ActionStep-BR-1: It is one actor doing one thing

An ActionStep is one sentence: one actor doing one thing.

- checked_by: agent
- violation: "TableGuest pays, and VenueStaff prints the receipt"
- fix: two steps, one per actor

### ActionStep-BR-2: It starts with its actor

It starts with its actor: a linked Actor, or `System`.

- checked_by: tool
- violation: "The guest pays by card"; "[`Bill`] is closed"
- fix: "[`TableGuest`] pays by card"; "System closes the [`Bill`]"

### ActionStep-BR-3: Its upstreams are what applies at it

The Normative items and the Knowledge that apply at it are its upstreams: items at product level, or UCRequirements of its own use case.

- checked_by: agent
- violation: "System closes the [`Bill`], so it can't be paid again", without BR-3
- fix: "... so it can't be paid again ([BR-3])"

### ActionStep-BR-4: It changes its home context only

It changes only the home context of its use case: its outcomes are Entities of that context. A change in another context is made by a use case of that context, which starts with what it receives, such as "System receives the new [`Tenant`]", and a Journey names the two.

- checked_by: tool, partly
- violation: `- outcomes: [`fulfilment/Order`]` in a use case of `ordering`; "System creates the fulfilment order" with no outcomes
- fix: a use case of `fulfilment` that creates it, after the use case of `ordering` in a Journey

### ActionStep-BR-5: A step outside the product is not verified

An ActionStep is outside the product, `outside(S)`, when neither its `service_provider` nor its `service_consumer` is a Context, such as a Role acting on an ExternalSystem.

```datalog
error("ActionStep-BR-5", V) :- upstream(V, S), outside(S), type(V, "VerificationCase").
why("ActionStep-BR-5", V, "{} happens outside the product, and has no VerificationCase downstream", S) :- upstream(V, S), outside(S), type(V, "VerificationCase").
```

- checked_by: tool, partly
- violation: a Scenario tagged with "[`VenueStaff`] bumps the order on the kitchen screen of the [`POS`]"
- fix: tag the step of the System that follows it

### ActionStep-BR-6: It names the ExternalSystem it acts on

When its actor acts on an ExternalSystem, the step names it, e.g. "VenueStaff bumps the order on the kitchen screen of the POS".

- checked_by: agent
- violation: "VenueStaff bumps the order"
- fix: "VenueStaff bumps the order on the kitchen screen of the [`POS`]"

### ActionStep-BR-7: Its actors are one of the combinations allowed

The Actors and the Contexts that it links, with `System` when it names the System, are one of these combinations, which give its `service_provider` and its `service_consumer`:

- A Role: the home context provides, the Role consumes, e.g. "[`TableGuest`] pays by card"
- A Role and a Context: the Context provides, the Role consumes; the step stays in its home context
- A Role and an ExternalSystem: the ExternalSystem provides, the Role consumes, outside the product, e.g. "[`VenueStaff`] bumps the order on the kitchen screen of the [`POS`]"
- Two Roles: outside the product, with no provider of ours, e.g. "[`VenueStaff`] hands the order to the [`Guest`]"
- The System: the home context provides, the primary actor consumes, e.g. "System closes the [`Bill`]"
- The System and a Role: the home context provides, the Role consumes, e.g. "System shows the [`Guest`] that the order is ready"
- The System and an ExternalSystem: the ExternalSystem provides, the home context consumes, e.g. "System places the order in the [`POS`]", "System reads the catalog from the [`POS`]"
- An ExternalSystem and a Channel: the home context provides, the ExternalSystem consumes, through the channel of the product that it calls, e.g. "[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]"

A step of an ExternalSystem names the channel it reaches the product through, and never the System, which the channel stands for; what an ExternalSystem returns to the System is part of the step of the System, e.g. "System reads the catalog from the [`POS`]". A RoleGroup counts as a Role.

- checked_by: tool
- violation: "[`KioskGuest`] pays at the [`CashMachine`], and the [`POS`] records the payment"; "[`PaymentProvider`] confirms the [`Payment`] to the System by webhook"
- fix: two steps: "[`KioskGuest`] pays at the [`CashMachine`]", "System receives the cash payment from the [`POS`]"; "[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]"

### ActionStep-BR-8: It serves one consumer

It serves one consumer: a step that would serve two, such as one that sets a state for the primary actor and shows it to another Role, is two steps. One action for one consumer may take several verbs, e.g. "System shows why, and offers to try again".

- checked_by: tool, partly
- violation: "System sets the [`fulfilment/Order`] to `Ready`, and shows the [`Guest`] and the [`VenueStaff`] that it is ready"
- fix: "System sets the [`fulfilment/Order`] to `Ready`"; the use cases that show it follow in a Journey

### ActionStep-BR-9: It names no channel as the place where it happens

The sentence of a step of a Role or of the System names no channel as the place where it happens: that is in its `channels`, see [ActionStep-BR-12](#actionstep-br-12-its-channels-are-channels-of-its-use-case), while a step of an ExternalSystem names the one it calls, see [ActionStep-BR-7](#actionstep-br-7-its-actors-are-one-of-the-combinations-allowed). A channel linked in a step is data, e.g. "[`ClientAdmin`] chooses the channels the [`Location`] offers, among [`TableQR`] and [`Kiosk`]".

- checked_by: agent
- violation: "System sets the [`fulfilment/Order`] to `Ready`, and shows it on the [`PickupScreen`]"
- fix: "System sets the [`fulfilment/Order`] to `Ready`"; the use case of the pickup screen shows it

### ActionStep-BR-10: Its outcomes are what it writes

Its outcomes are the Entities of the product that it writes: it creates them, changes them, or moves them into a state. What it only reads or shows is not an outcome, and neither is a write into an ExternalSystem.

- checked_by: agent
- violation: "System shows the [`PickupNumber`]" with `- outcomes: [`PickupNumber`]`; "System adds a [`CartLine`]" with no outcomes
- fix: no outcomes; `- outcomes: [`CartLine`]`

### ActionStep-BR-11: Its outcomes are in its sentence

Every outcome is also linked in the sentence of the step, so that the two do not drift apart.

- checked_by: tool
- violation: "System sets the order to `Ready`" with `- outcomes: [`fulfilment/Order`] `Ready``
- fix: "System sets the [`fulfilment/Order`] to `Ready`"

### ActionStep-BR-12: Its channels are channels of its use case

A step that names no channels happens on all the channels of its use case. One that happens on some of them only names those, in its sub-bullet `- channels:`, links separated by commas, each one of the channels of its use case, and each once; e.g. "[`Guest`] chooses to eat in or to take away", in the extension "1a. At the kiosk, the guest chooses the order type first", with ``- channels: [`Kiosk`]``. A step of an ExternalSystem happens on the channel that its sentence names, and one outside the product on none ([ActionStep-BR-7](#actionstep-br-7-its-actors-are-one-of-the-combinations-allowed)): neither needs the sub-bullet. So whoever reads a step, or looks for the tests of a Scenario, knows where it happens.

- checked_by: tool, partly
- violation: ``- channels: [`Kiosk`]`` in a use case with ``- channels: [`TableQR`]``; ``- channels: at the kiosk``; a step at the kiosk only, with no `channels`, in a use case with ``- channels: [`TableQR`], [`Kiosk`]``
- fix: `Kiosk` among the channels of the use case, or the step in the use case of the kiosk; ``- channels: [`Kiosk`]``
