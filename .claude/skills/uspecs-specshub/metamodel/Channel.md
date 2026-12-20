# Channel

A medium that the product provides, through which an Actor, a Role or an ExternalSystem, reaches it, or sees what it does, such as a web page, an API, or the use of an app by one kind of user; a channel is a use, not an app, and one app may hold several channels, each with its actors and its design, the app named in their descriptions. A channel says what it is for, not how it is built: its medium, a screen, an API, or a command line, is its design, whose `_index.md` says its class, see [ChannelDesign](ChannelDesign.md); a channel with no design has no folder in `design/channels/`. Channels are defined at product level, and use cases name them. Who uses a channel are the actors of its channel grants, under `## Channel grants` of its file, see [ChannelGrant](ChannelGrant.md).

- extends: [LanguageItem](LanguageItem.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                                                                                                                         |
| ------------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `channel_grants: ChannelGrant+`       | section | Who may use it, under `## Channel grants`, each a `###` item, e.g. the Roles that use an app, or the ExternalSystems that call an API; written, not derived from the use cases, which are checked against them, see [ChannelGrant](ChannelGrant.md) and [UseCase-BR-16](UseCase.md#usecase-br-16-its-actors-are-granted-its-channels) |

## Rules

### Channel-BR-1: Its ID is a noun for the medium

Its ID is a noun for the medium, e.g. `Kiosk`, `PickupScreen`, `PaymentWebhook`.

- checked_by: agent
- violation: `OrderOnline`
- fix: `PickupQR`, the medium the guest orders through

### Channel-BR-2: It is owned by the product

The product owns a channel: a device, an app, or an interface of an ExternalSystem, such as the kitchen screen or the API of a POS, is never a channel, and a use case does not list it.

- checked_by: agent
- violation: a channel `StaffDevices` for the kitchen screens and handhelds of the POS
- fix: no channel; the steps name the POS, and the POS lists its devices
