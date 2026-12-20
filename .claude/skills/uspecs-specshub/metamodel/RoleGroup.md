# RoleGroup

A named set of Roles that perform the same use cases, e.g. `FrontOfHouse`, with `Waiter` and `Host`: the one primary actor of a use case that several Roles perform, and the actor of its steps. It is no user class: it has no needs and specializes nothing, and a Role may belong to several groups. ExternalSystems have no group; each is named on its own.

- extends: [Actor](Actor.md)

## Fields

| Field            | Written | Meaning                                                                            |
| ---------------- | ------- | ---------------------------------------------------------------------------------- |
| `members: Role+` | bullet  | Its Roles, two or more, see [RoleGroup-BR-1](#rolegroup-br-1-its-members-are-two-or-more-roles) |

## Rules

### RoleGroup-BR-1: Its members are two or more Roles

Its members are two or more Roles, each named once.

- checked_by: tool
- violation: `- members: [`Waiter`]`; `- members: [`Waiter`], [`Waiter`]`
- fix: `- members: [`Waiter`], [`Host`]`

### RoleGroup-BR-2: Its name is a plural or collective noun for its members

Its name is a plural or collective noun for its members, with no prefix or suffix, e.g. `FrontOfHouse` or `Cashiers`, never `WaiterGroup`.

- checked_by: agent
- violation: `# WaiterGroup: Waiter group`
- fix: `# FrontOfHouse: Front of house`
