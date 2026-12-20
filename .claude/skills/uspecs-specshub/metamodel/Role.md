# Role

A user class: people who use the product in one way, e.g. `KioskGuest`; a persona, an invented representative of one, has no element. A Role may specialize another Role, e.g. `KioskGuest` specializes `Guest`: it does all that the other does, so the Roles form a tree, which the overview draws.

- extends: [Actor](Actor.md)

## Fields

| Field                          | Written | Meaning                                                                                                |
| ------------------------------ | ------- | ------------------------------------------------------------------------------------------------------ |
| `specializes: Role` (optional) | bullet  | The Role it specializes, and does all that one does, e.g. `Guest` for `KioskGuest`; one, never several |
| `needs`                        | bullet  | What it needs from the product, e.g. "Fast, obvious, large-target ordering"                            |
| `kept_as: ModelElement*` (optional) | bullet | The Entities that keep its people as records, when the product keeps them, at most one per context, each with the data its context needs, e.g. `staff/Waiter`, see [Role-BR-3](#role-br-3-its-data-is-held-by-the-entity-it-is-kept-as) |

## Rules

### Role-BR-1: No loop of specializations

Following `specializes` from a Role never comes back to it.

- checked_by: tool
- violation: `Guest` specializes `KioskGuest`, and `KioskGuest` specializes `Guest`
- fix: only `KioskGuest` specializes `Guest`

### Role-BR-2: A person with two jobs is no Role

A Role specializes one Role at most; a person who plays two Roles, such as an owner who also works the counter, plays both, and is no Role of their own.

- checked_by: agent
- violation: a Role `OwnerOnShift`, for the owner who also works the counter
- fix: no such Role; the steps name the `ClientAdmin` or the `VenueStaff`

### Role-BR-3: Its data is held by the Entity it is kept as

A Role has no fields of data: when the product keeps its people as records, such as staff with a name, a code, and permissions, an Entity of the context that keeps them holds that data, the Role names it in `kept_as`, and a field that refers to one of them links the Entity, never the Role. The Role is who acts in the use cases, and the Entity what the product keeps of them. Each context that keeps them has an Entity of its own, with the data it needs, see [Context-BR-3](Context.md#context-br-3-a-term-belongs-to-one-context); `kept_as` names at most one per context.

- checked_by: tool, partly
- violation: `- kept_as: [`Guest`]`, a Role; `- kept_as: [`staff/Waiter`], [`staff/Employee`]`, two of one context; a field `served_by: [`VenueStaff`]`, which links a Role
- fix: `- kept_as: [`staff/Waiter`]`, an Entity of `staff`, or `[`staff/Waiter`], [`payroll/Employee`]`, one per context; `served_by: [`staff/Waiter`]`
