# Entity

A [ModelElement](ModelElement.md) with identity: people tell one from another, whether or not it changes, e.g. a feedback that is never edited, a receipt, or a log entry. It is written with `- type: Entity`.

An entity may be owned by another entity of its context, its `owner`, which holds it by a field: the owner is the root of an aggregate, and its parts are created and removed with it; a rule across its parts goes in the `## Rules` of the owner. A step that writes a part has the part as its outcome, since the owner is known from the model.

The lifecycle of an entity is a field: its states are the values of an [Enum](Enum.md), named in the words of the business, e.g. `OrderStatus`, the type of a field of the entity, e.g. `status: [`OrderStatus`]`, and `transitions of status` says what moves it from one state to another, see [Transition](Transition.md). An entity may have two lifecycles, each a field of its own Enum; an outcome then names the field whose state it gives, e.g. `[`Order`].payment `Paid``. A lifecycle may be computed by a rule, see [Attribute](Attribute.md): its rule gives the states it says, and steps move it by its transitions, so that it keeps its state where its rule gives none.

- extends: [ModelElement](ModelElement.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                         |
| ------------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `identity` (optional)                 | bullet  | How people tell one from another, e.g. "its table; one bill per open tab"                                                                                       |
| `owner: ModelElement` (optional)      | bullet  | The entity of the same context that owns it and holds it by a field, which makes that entity the root of an aggregate                                          |
| `fields: Attribute*`                  | bullet  | Every field that carries a product decision, see [Attribute](Attribute.md)                                                                                      |
| `transitions of <field>: Transition*` | bullet  | A lifecycle: the field it moves, in its name, e.g. `transitions of status`, and what moves it from one state to another, see [Transition](Transition.md)        |

## Rules

### Entity-BR-1: Its owner is an entity of its context

An owner is an entity of the same context.

- checked_by: tool
- violation: `BillLine` of `payments` owned by `ordering/Order`
- fix: owned by `Bill` of `payments`

### Entity-BR-2: An owned entity is held by a field of its owner

An owned entity is held by a field of its owner, so that the aggregate reads from its root too.

- checked_by: tool
- violation: `- owner: [`Cart`]` in `CartLine`, and no field of `Cart` holds a `CartLine`
- fix: `- lines*: [`CartLine`]` in the fields of `Cart`

### Entity-BR-3: Its lifecycle is a field

A lifecycle is a field of the entity, of one value, whose type is an Enum of its states, and `transitions of` that field, each state of a transition a value of the Enum; the states have one list, the Enum, which a channel, a rule, or a condition names too.

- checked_by: tool
- violation: `- states:` with `- Open -> Paid: the outstanding amount reaches zero`; `- transitions of status:` where `status` is no field of the entity, or is a `string(20)`; `- Open -> Settled`, where `BillStatus` has no `Settled`
- fix: `- status: [`BillStatus`]` among the fields, an Enum `BillStatus` with the values `Open, Paid`, and `- transitions of status:` with `- Open -> Paid: the outstanding amount reaches zero`; `- Open -> Paid`

### Entity-BR-4: Every state is reached

Every state of a lifecycle is reached: its initial state, which no transition enters and no rule gives, by any outcome of the entity, since the entity is created in it; every other state by an outcome with that state, or by a row of the decision table of the rule that computes the lifecycle. A state that nothing reaches is behaviour that no use case or rule states, or a state that the model does not need.

- checked_by: tool
- violation: `- Received -> Cancelled: venue staff cancel it in the POS`, and no step has the outcome `[`fulfilment/Order`] `Cancelled``
- fix: the step that sets it, e.g. "System sets the [`fulfilment/Order`] to `Cancelled`" after the POS reports the cancellation; or no value `Cancelled`
