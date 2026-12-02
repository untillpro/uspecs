# Grant

A grant of an [AccessRule](AccessRule.md), a `###` item under `## Grants` of its file, e.g. `AR-1-1`: a mask over who, what, and how, which enables what it covers. Its fields say who it is for, its scope, and its operations, which the tool reads; its description, optional, says only what the fields cannot, a condition or a nuance, e.g. "only if their [`staff/Waiter`] has the permission `Refund`". It applies at the requests it enables, and is verified by Scenarios, as a requirement is.

A Role that no grant names is unrestricted within its use cases. A Role that a grant names, directly, through a RoleGroup, or as a Role it specializes, is restricted: it may make only the requests that its grants cover, deny by default, and its grants add up, whatever rule they are in. A grant over `all` or over whole contexts is a default grant, which no step cites; a grant over entity groups, Entities, or fields is a narrow grant, cited at the requests it enables. A restriction that is no plain operation on data names the operation on the Entity it concerns, e.g. "no refund" as no `create` on the refund. The words request, answer, operation, and scope are in the [glossary](README.md#glossary).

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                            | Written | Meaning                                                                                                                                                                         |
| ------------------------------------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `actors: (Role \| RoleGroup \| ExternalSystem)+` | bullet  | Who it is for; a RoleGroup counts as each of its members                                                                                                                        |
| `entities: EntityRef+`                           | bullet  | Its scope, separated by commas: `all`; contexts, each every Entity of it; entity groups, each every Entity of it; Entities; or fields of an Entity, one after a dot, two or more in parentheses after a dot, as outcomes name them |
| `except: EntityRef+` (optional)                  | bullet  | What its scope leaves out, in the form of `entities`, with `all` or contexts only                                                                                               |
| `operations: Operation+`                         | bullet  | The operations it enables, separated by commas, see [Enum types](EnumTypes.md)                                                                                                  |

## Rules

### Grant-BR-1: Its scope

Its scope is `all` alone, contexts, or entity groups, Entities, and fields of an Entity, never a mix of the broad and the narrow; `except` goes with `all` or contexts only, and leaves out entity groups, Entities, or fields of an Entity.

- checked_by: tool
- violation: `- entities: [`staff`], [`menu/Article`]`; `- entities: [`Bill`]` with `- except: [`Bill`].tip`; `- entities: [`Bill`].cost`, where `Bill` has no field `cost`; `- entities: [`Allergen`]`, an Enum
- fix: two grants, `[`staff`]` and `[`menu/Article`]`; `- entities: [`Bill`].(lines, total)`; `- entities: [`Bill`].tip`

### Grant-BR-2: Covered, and cited when narrow

A request of a restricted actor is covered by a grant of the actor, or of one of the members of its RoleGroup, or the use case refuses it to those members in an extension, which the agent checks. A request names the narrow grants that cover it, in parentheses at the end of its step, and no default grant.

- checked_by: tool
- violation: in a use case of `KioskGuest`, a restricted Role, "[`KioskGuest`] cancels the [`Order`]", answered by `deleted [`Order`]`, which no grant of `KioskGuest` covers; "[`Waiter`] gives a refund", enabled by AR-2-2, a narrow grant, with no `([AR-2-2])`; a step that cites AR-2-1, a default grant
- fix: a grant of `delete` on `Order`, or no such step; `([AR-2-2])` at the request; no citation of AR-2-1

### Grant-BR-3: No grant that another covers

A narrow grant enables something that no other grant of the same actor enables already: a grant over `all` that does not leave its scope out, by `except`, makes it meaningless, and its condition with it.

- checked_by: tool
- violation: AR-2-1 over `all`, with no `except`, and AR-2-2 over `[`Bill`].refunds` with the condition of a permission, both of `Waiter`
- fix: `- except: [`Bill`].refunds` in AR-2-1

### Grant-BR-4: A value or a state in its description

A word in backticks in its description is a value of a field, or a state, of an Entity or a ValueObject that the description links, as in a precondition, see [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-with-its-element).

- checked_by: tool
- violation: "only if their [`staff/Waiter`] has the permission `Refnd`"
- fix: "only if their [`staff/Waiter`] has the permission `Refund`"

### Grant-BR-5: Its description says no more than its condition

Its description, when it has one, says only what its fields cannot: a condition, such as a permission, or a nuance, such as "clearing a field counts as deleting it"; never who, what, or how, which its fields say.

- checked_by: agent
- violation: "Support sees and changes the records of staff and menu", next to the fields that say it
- fix: no description

### Grant-BR-6: `all` for a Role that does nearly everything

A scope of `all` is for a Role that may do nearly everything in the product, such as an administrator; a Role that works in some areas gets the contexts it works in, and the operations it needs, so that what it may not do, such as deleting, stays denied.

- checked_by: agent
- violation: a grant of `Waiter` over `all`, with `see, change, create, delete`, where waiters take orders and payments
- fix: `- entities: [`ordering`], [`payment`]` with `- operations: see, change, create`, and `see` on the menu in a grant of its own
