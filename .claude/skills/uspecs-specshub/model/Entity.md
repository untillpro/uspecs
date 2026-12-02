# Entity

A [ModelElement](ModelElement.md) with identity: people tell one from another, whether or not it changes, e.g. a feedback that is never edited, a receipt, or a log entry. It is written with `- type: Entity`.

An entity may be owned by another entity of its context, its `owner`, which holds it by a field: the owner is the root of an aggregate, and its parts are created and removed with it; a rule across its parts goes in the `## Rules` of the owner. A step that writes a part has the part as its outcome, since the owner is known from the model.

- extends: [ModelElement](ModelElement.md)

## Fields

| Field                            | Written | Meaning                                                                                                                  |
| -------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------ |
| `identity` (optional)            | bullet  | How people tell one from another, e.g. "its table; one bill per open tab"                                                |
| `owner: ModelElement` (optional) | bullet  | The entity of the same context that owns it and holds it by a field, which makes that entity the root of an aggregate   |
| `fields: Attribute*`             | bullet  | Every field that carries a product decision, see [Attribute](Attribute.md)                                               |
| `states: Transition*`            | bullet  | The states it moves through, and what moves it, see [Transition](Transition.md)                                          |

## Rules

### Entity-BR-1: Its owner

An owner is an entity of the same context.

- checked_by: tool
- violation: `BillLine` of `payments` owned by `ordering/Order`
- fix: owned by `Bill` of `payments`

### Entity-BR-2: Held by its owner

An owned entity is held by a field of its owner, so that the aggregate reads from its root too.

- checked_by: tool
- violation: `- owner: [`Cart`]` in `CartLine`, and no field of `Cart` holds a `CartLine`
- fix: `- lines*: [`CartLine`]` in the fields of `Cart`

### Entity-BR-3: States that others refer to

When something else refers to the states of an entity, they are an enum of their own, as `OrderStatus` is.

- checked_by: agent
- violation: a channel that shows the states of `Order`, which only `states:` of `Order` lists
- fix: an enum `OrderStatus` with those values, as the type of a field of `Order`

### Entity-BR-4: Every state is reached

Every state of an entity is reached by a step: its initial state, which no transition enters, by any outcome of the entity, since the entity is created in it; every other state by an outcome with that state. A state that no step reaches is behaviour that no use case states, or a state that the model does not need.

- checked_by: tool
- violation: `- Received -> Cancelled: venue staff cancel it in the POS`, and no step has the outcome `[`fulfilment/Order`] `Cancelled``
- fix: the step that sets it, e.g. "System sets the [`fulfilment/Order`] to `Cancelled`" after the POS reports the cancellation; or no state `Cancelled`
