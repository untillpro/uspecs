# EntityGrant

A grant of data of an [AccessRule](AccessRule.md), a `###` item under `## Entity grants` of its file, e.g. `AR-1-1`: a mask over who, what, and how, which enables what it covers. Its fields say who it is for, its scope, its operations, and the condition under which it holds, which the tool reads; its description, optional, says only what the fields cannot, a nuance, e.g. "clearing a field counts as deleting it". It applies at the requests it enables, and is verified by Scenarios, as a requirement is; it may name as upstreams the BusinessRule that it enforces, e.g. "Only a manager voids a paid bill", and a ProductGoal. An entity grant scopes data; who may use a channel at all is a [ChannelGrant](ChannelGrant.md).

A Role that no entity grant names is unrestricted within its use cases. A Role that an entity grant names, directly, through a RoleGroup, or as a Role it specializes, is restricted: it may make only the requests that its entity grants cover, deny by default, and its entity grants add up, whatever rule they are in; a channel grant restricts no data. A grant over `all` or over whole contexts is a default grant, which no step cites; a grant over entity groups, Entities, or fields is a narrow grant, cited at the requests it enables. A restriction that is no plain operation on data names the operation on the Entity it concerns, e.g. "no refund" as no `create` on the refund. The words request, answer, operation, and scope are in [Terms](#terms).

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                            | Written | Meaning                                                                                                                                                                         |
| ------------------------------------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `actors: (Role \| RoleGroup \| ExternalSystem)+` | bullet  | Who it is for; a RoleGroup counts as each of its members                                                                                                                        |
| `entities: EntityRef+`                           | bullet  | Its scope, separated by commas: `all`; contexts, each every Entity of it; entity groups, each every Entity of it; Entities; or fields of an Entity, one after a dot, two or more in parentheses after a dot, as outcomes name them |
| `except: EntityRef+` (optional)                  | bullet  | What its scope leaves out, in the form of `entities`, with `all` or contexts only                                                                                               |
| `operations: Operation+`                         | bullet  | The operations it enables, separated by commas, see [Enum types](EnumTypes.md)                                                                                                  |
| `when: Condition+` (optional)                    | bullet  | The condition under which it holds, on a field of a linked Entity or ValueObject, in the form of [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked), e.g. ``[`staff/Waiter`].permissions has `Refund` ``, or a sub-bullet each for several, which all hold |
| `progress: Progress` (optional) | bullet | How far it is, written by hand while no Scenario verifies it: `implemented`, once it is built, then `verified` in its place, once someone saw it hold on the real product; none before, see [TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it) |

## Terms

- Request: a step of a Role, a RoleGroup, or an ExternalSystem, which asks the System for something; the entity grants are checked against requests
- Answer: the step of the System right after a request; its outcomes, with those of the request itself, give the operation of the request
- Operation: what a request does with its Entities: `see` when neither it nor its answer writes anything, `change` for an outcome with no word, `create` for an outcome `new`, and `delete` for an outcome `deleted`, see [Outcome](Outcome.md)
- Scope: what a grant covers: `all`, contexts, entity groups, Entities, or fields of an Entity; `except` leaves parts of `all` or of contexts out
- Default grant: a grant over `all` or over whole contexts; it holds at every request of its actors in its scope, and no step cites it
- Narrow grant: a grant over entity groups, Entities, or fields; it is cited at the requests it enables, so that a reader of the use case sees its condition
- Restricted Role: a Role that an entity grant names, directly, through a RoleGroup, or as a Role that it specializes; it may make only the requests that its entity grants cover, and a Role that no entity grant names is unrestricted within its use cases

## Rules

### EntityGrant-BR-1: Its scope is broad or narrow, never a mix

Its scope is `all` alone, contexts, or entity groups, Entities, and fields of an Entity, never a mix of the broad and the narrow; `except` goes with `all` or contexts only, and leaves out entity groups, Entities, or fields of an Entity.

- checked_by: tool
- violation: `- entities: [`staff`], [`menu/Article`]`; `- entities: [`Bill`]` with `- except: [`Bill`].tip`; `- entities: [`Bill`].cost`, where `Bill` has no field `cost`; `- entities: [`Allergen`]`, an Enum
- fix: two grants, `[`staff`]` and `[`menu/Article`]`; `- entities: [`Bill`].(lines, total)`; `- entities: [`Bill`].tip`

### EntityGrant-BR-2: A request is covered by a grant, and cites the narrow ones

A request of a restricted actor is covered by an entity grant of the actor, or of one of the members of its RoleGroup, or the use case refuses it to those members in an extension, which the agent checks. A request names the narrow entity grants that cover it, in parentheses at the end of its step, and no default grant.

- checked_by: tool
- violation: in a use case of `KioskGuest`, a restricted Role, "[`KioskGuest`] cancels the [`Order`]", answered by `deleted [`Order`]`, which no grant of `KioskGuest` covers; "[`Waiter`] gives a refund", enabled by AR-2-2, a narrow grant, with no `([AR-2-2])`; a step that cites AR-2-1, a default grant
- fix: a grant of `delete` on `Order`, or no such step; `([AR-2-2])` at the request; no citation of AR-2-1

### EntityGrant-BR-3: No grant that another covers

A narrow entity grant enables something that no other entity grant of the same actor enables already: one over `all` that does not leave its scope out, by `except`, makes it meaningless, and its condition with it.

- checked_by: tool
- violation: AR-2-1 over `all`, with no `except`, and AR-2-2 over `[`Bill`].refunds` with the condition of a permission, both of `Waiter`
- fix: `- except: [`Bill`].refunds` in AR-2-1

### EntityGrant-BR-4: A word in backticks in its description is a value or a state of a linked element

A word in backticks in its description is a value of a field, or a state, of an Entity or a ValueObject that the description links, as in a precondition, see [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked).

- checked_by: tool
- violation: "a [`Bill`] that is `Payed` counts as closed"
- fix: "a [`Bill`] that is `Paid` counts as closed"

### EntityGrant-BR-5: Its description says no more than its condition

Its description, when it has one, says only what its fields cannot, a nuance, such as "clearing a field counts as deleting it"; never who, what, how, or under which condition, which its fields say.

- checked_by: agent
- violation: "Support sees and changes the records of staff and menu", next to the fields that say it; "A waiter gives a refund only if their [`staff/Waiter`] has the permission `Refund`", with no `when`
- fix: no description; ``- when: [`staff/Waiter`].permissions has `Refund` ``

### EntityGrant-BR-6: `all` for a Role that does nearly everything

A scope of `all` is for a Role that may do nearly everything in the product, such as an administrator; a Role that works in some areas gets the contexts it works in, and the operations it needs, so that what it may not do, such as deleting, stays denied.

- checked_by: agent
- violation: a grant of `Waiter` over `all`, with `see, change, create, delete`, where waiters take orders and payments
- fix: `- entities: [`ordering`], [`payment`]` with `- operations: see, change, create`, and `see` on the menu in a grant of its own

### EntityGrant-BR-7: Its condition is in its `when`

A grant that holds only under a condition, such as a permission of the person, says so in its `when`, after `operations`: a condition on a field of a linked Entity or ValueObject, in the form of [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked), or a sub-bullet each for several, which all hold; the tool checks its form, its field, and its values, as those of `applies_when`, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when).

- checked_by: tool
- violation: ``- when: the waiter may refund``; ``- when: [`staff/Waiter`].permissions is `Refund` ``
- fix: ``- when: [`staff/Waiter`].permissions has `Refund` ``
