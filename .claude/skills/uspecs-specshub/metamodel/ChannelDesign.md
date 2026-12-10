# ChannelDesign

The design of one channel of the product: how a person or another system reaches the product through it. It is a folder of `design/channels/`, named by the ID of its [Channel](Channel.md), e.g. `design/channels/TableQR/`, and of the kind of its channel: a [UIDesign](UIDesign.md) for a channel of kind `ui`. The kinds `api` and `cli` have no design yet: an APIDesign and a CLIDesign come when a specification needs them. It is abstract, and neither a SpecificationItem nor traced; its items are.

## Rules

### ChannelDesign-BR-1: Named by its channel

The folder of a channel design is named by the ID of a Channel of the product, of a kind that has a design, `ui`.

- checked_by: tool
- violation: `design/channels/QR/`, where the channel is `TableQR`; `design/channels/PaymentWebhook/`, a channel of kind `api`
- fix: `design/channels/TableQR/`; no folder for the webhook until the kind `api` has a design
