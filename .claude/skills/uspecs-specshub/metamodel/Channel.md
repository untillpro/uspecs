# Channel

A medium that the product provides, through which an Actor, a Role or an ExternalSystem, reaches it, or sees what it does, such as a web page, an API, or the use of an app by one kind of user; a channel is a use, not an app, and one app may hold several channels, each with its actors, its shell, and its design, the app named in their descriptions. Channels are defined at product level, and use cases name them. Who uses a channel are the actors of its channel grants, under `## Channel grants` of its file, see [ChannelGrant](ChannelGrant.md).

- extends: [LanguageItem](LanguageItem.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                                                                                                                         |
| ------------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `kind: ChannelKind`                   | bullet  | How it is reached, and so how its design is written in `design/channels/`, see [ChannelDesign](ChannelDesign.md): `ui`, a user interface, such as an app or a web page; `api`, an interface that other systems call, a webhook too; `cli`, a command line |
| `channel_grants: ChannelGrant+`       | section | Who may use it, under `## Channel grants`, each a `###` item, e.g. the Roles that use an app, or the ExternalSystems that call an API; written, not derived from the use cases, which are checked against them, see [ChannelGrant](ChannelGrant.md) and [UseCase-BR-16](UseCase.md#usecase-br-16-its-actors-and-its-channels) |

## Rules

### Channel-BR-1: A noun for the medium

Its ID is a noun for the medium, e.g. `Kiosk`, `PickupScreen`, `PaymentWebhook`.

- checked_by: agent
- violation: `OrderOnline`
- fix: `PickupQR`, the medium the guest orders through

### Channel-BR-2: Owned by the product

The product owns a channel: a device, an app, or an interface of an ExternalSystem, such as the kitchen screen or the API of a POS, is never a channel, and a use case does not list it.

- checked_by: agent
- violation: a channel `StaffDevices` for the kitchen screens and handhelds of the POS
- fix: no channel; the steps name the POS, and the POS lists its devices
