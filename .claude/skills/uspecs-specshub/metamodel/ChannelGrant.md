# ChannelGrant

A grant of a [Channel](Channel.md), a `###` item under `## Channel grants` of the file of its channel, e.g. `KitchenScreen-CG-1`: which actors may use the channel at all, and under which condition. Who uses a channel are the actors of its channel grants, deny by default: a channel is used only by the actors that its channel grants name, so every channel has one at least, a public one too, e.g. the guest on a web page, and an ExternalSystem on the webhook it calls. A channel grant restricts no data, and an [EntityGrant](EntityGrant.md) no channel. Its description, optional, says only what the fields cannot, a nuance. One with a `when` is verified by Scenarios, as a requirement is, tagged with its ID, e.g. `@KitchenScreen-CG-1`; one without is no more than whom the channel is for. It may name as upstreams the BusinessRule that it enforces, and a ProductGoal, which a grant of a channel that no use case names yet reaches a goal by.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                            | Written | Meaning                                                                                                                                                                                                    |
| ------------------------------------------------ | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `actors: (Role \| RoleGroup \| ExternalSystem)+` | bullet  | Who may use its channel; a RoleGroup counts as each of its members, and a Role for the Roles that specialize it                                                                                           |
| `when: Condition+` (optional)                    | bullet  | The condition under which they may, on a field of a linked Entity or ValueObject, in the form of [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked), e.g. ``[`staff/Waiter`].permissions has `UseKitchenScreen` ``, or a sub-bullet each for several, which all hold |
| `progress: Progress` (optional) | bullet | How far it is, written by hand while no Scenario verifies it: `implemented`, once it is built, then `verified` in its place, once someone saw it hold on the real product; none before, see [TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it) |

## Rules

### ChannelGrant-BR-1: Every channel has a channel grant

Every channel of the product has `## Channel grants`, with a channel grant at least, each a `###` item whose ID is the ID of the channel, `-CG-`, and a number, e.g. `KitchenScreen-CG-1`.

- checked_by: tool
- violation: a channel `Kiosk` with no `## Channel grants`; `### G1: Kiosk guests`
- fix: `## Channel grants` with `### Kiosk-CG-1: Kiosk guests`, `- actors: [`KioskGuest`]`

### ChannelGrant-BR-2: Its condition is in its `when`

A channel grant that holds only under a condition, such as a permission of the person, says so in its `when`, after `actors`, in the form of [UseCase-BR-15](UseCase.md#usecase-br-15-a-state-or-a-value-is-written-with-its-element-linked), or a sub-bullet each for several, which all hold; the tool checks its form, its field, and its values, as those of `applies_when`, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when). A condition that is no field, such as a password that is wrong, is authentication, and no grant.

- checked_by: tool
- violation: ``- when: the waiter may use the kitchen screen``; a description "Only a waiter with the permission to use the kitchen screen", with no `when`
- fix: ``- when: [`staff/Waiter`].permissions has `UseKitchenScreen` ``
