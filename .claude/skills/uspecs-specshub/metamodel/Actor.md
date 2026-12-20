# Actor

Someone or something that acts in a step of a use case. It is one of four types: a [Role](Role.md), a [RoleGroup](RoleGroup.md) of Roles that act alike, an [ExternalSystem](ExternalSystem.md), or the [System](System.md). A use case that starts at a set time starts with a step of the System, e.g. "System starts the daily report at 06:00"; the time is not an actor.

- extends: [LanguageItem](LanguageItem.md)

## Fields

| Field                           | Written | Meaning                                                                                                                                                         |
| ------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `type`                          | bullet  | `Role`, `RoleGroup`, or `ExternalSystem`, which its folder `actors/` does not tell, see [BR-24](../rules/BR-24.md); the System has no file                       |
| `applies_in: Scope+` (optional) | bullet  | The variants where the product deals with it, see [Variation](Variation.md) and [Actor-BR-3](#actor-br-3-an-actor-scoped-to-variants-takes-part-only-in-them); none means everywhere |

## Rules

### Actor-BR-1: It has a name, unless its ID is one plain word

Its name is required, e.g. "Kiosk guest" for the ID `KioskGuest`, unless its ID is one plain word, such as `Mailer`.

- checked_by: tool
- violation: `# KioskGuest`
- fix: `# KioskGuest: Kiosk guest`

### Actor-BR-2: Its description says who or what it is

Its description says who or what it is.

- checked_by: agent
- violation: an ExternalSystem `POS` with no description
- fix: "The POS of the venue, which holds its orders, its open tabs, and its bills."

### Actor-BR-3: An actor scoped to variants takes part only in them

An actor scoped to variants takes part only where its path runs in them: it is the primary actor of a use case, the actor of a step, or named in a step, only in a use case or an extension whose `applies_in`, its own or that of its context, names no variant outside the scope of the actor, counting the variants of a group and the regions within a variant; never in a path that runs everywhere. It is for an actor what [BR-27](../rules/BR-27.md) is for a Normative item or a Knowledge item. The System is never scoped.

- checked_by: tool
- violation: "4. System has the [`Payment`] signed by the [`FiscalDevice`]" in the main path of a use case that holds everywhere, with `FiscalDevice` scoped to ``[`Market`] `Austria` ``
- fix: the step in the extension "4b. In Austria, the payment is signed", whose `applies_in` is ``[`Market`] `Austria` ``
