# Outcome

An [Entity](Entity.md) that an ActionStep writes, whether it creates it, changes it, or deletes it, the fields it writes, and the state it moves into, written in the `outcomes` of the step, see [format.md](../format/use-cases.md#use-cases). A change of fields is the Entity with its fields, e.g. "System applies the changes of prices" with `- outcomes: [`Article`].price`, or the Entity alone, when the sentence of the step says which fields change. An outcome may name an [EntityGroup](EntityGroup.md), and stands then for one of its Entities.

## Fields

| Field                         | Written    | Meaning                                                                                                                       |
| ----------------------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `change` (optional)           | sub-bullet | `new` before the link when the step creates the Entity, `deleted` when it deletes it; none when it changes it, the common case |
| `entity: ModelElement`        | sub-bullet | The Entity it writes, or an EntityGroup, a link                                                                              |
| `fields: Attribute*` (optional) | sub-bullet | The fields of the Entity that it writes, after the link: one after a dot, e.g. `.price`, two or more in parentheses after a dot, e.g. `.(price, vat)` |
| `state` (optional)            | sub-bullet | The state it moves into, in backticks after the link and its fields, e.g. `Ready`; of an Entity with two lifecycles, the field of the lifecycle is among its fields, e.g. `[`Order`].payment `Paid`` |

## Rules

### Outcome-BR-1: An outcome is `new` or `deleted`, an Entity, its fields, and its state, in that order

`- outcomes:` is a sub-bullet of its step: the outcomes separated by commas, each `new` or `deleted` if it creates or deletes, then a link to an Entity, then the fields it writes, if the step names them: one after a dot, two or more in parentheses after a dot, separated by commas; then its state in backticks when it moves into one.

- checked_by: tool
- violation: `- outcomes: the order is ready`; `- outcomes: [`Article`] price`; `- outcomes: [`Article`].(price)`; `- outcomes: created [`Order`]`
- fix: `- outcomes: [`fulfilment/Order`] `Ready``; `- outcomes: [`Article`].price`; `- outcomes: [`Article`].price`, or `[`Article`].(price, vat)`; `- outcomes: new [`Order`]`

### Outcome-BR-2: It names an Entity or an EntityGroup

An outcome names an Entity, or an EntityGroup: never a value object, an enum, or a simple type, which is written through the Entity that holds it.

- checked_by: tool
- violation: `- outcomes: [`Tip`]` for a tip on a payment
- fix: `- outcomes: [`Payment`]`

### Outcome-BR-3: Its state is a state of its Entity

The state of an outcome is a state of its Entity, a value of the Enum of its lifecycle; of an EntityGroup, a state of each of its Entities. An Entity with two lifecycles has the field of the one it moves among the fields of the outcome.

- checked_by: tool
- violation: `- outcomes: [`fulfilment/Order`] `Done``; `- outcomes: [`Order`] `Paid``, where `Order` has `transitions of status` and `transitions of payment`
- fix: `- outcomes: [`fulfilment/Order`] `Collected``; `- outcomes: [`Order`].payment `Paid``

### Outcome-BR-4: Its fields are fields of its Entity

The fields of an outcome are fields of its Entity, each once: those its `fields` name, never an inner field of an inline ValueObject, which is written through the field that holds it. An outcome of an EntityGroup names no fields, as its Entities have fields of their own; a step that writes one field names the Entity.

- checked_by: tool
- violation: `- outcomes: [`Article`].cost`, where `Article` has no field `cost`; `- outcomes: [`Article`].(price, price)`; `- outcomes: [`Bill`].vat_rate`, an inner field of `vat*`; `- outcomes: [`MenuItems`].price`
- fix: `- outcomes: [`Article`].price`; `- outcomes: [`Bill`].vat`; `- outcomes: [`Article`].price`

### Outcome-BR-5: It is `new` when it creates its Entity, and `deleted` with no fields and no state

An outcome that moves its Entity into a state that no transition enters, and no rule gives, creates it, and is `new`. An outcome `deleted` names no fields and no state: the record is gone, as its user sees it, whatever the product keeps underneath; a record that stays with a status moves into a state, such as `Erased`. Deleting an owner deletes its parts, which are not named.

- checked_by: tool
- violation: `- outcomes: [`Order`] `Placed``, where no transition enters `Placed`; `- outcomes: deleted [`Voucher`] `Used``
- fix: `- outcomes: new [`Order`] `Placed``; `- outcomes: deleted [`Voucher`]`, or `[`Voucher`] `Used``
