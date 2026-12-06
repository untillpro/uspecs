# Enum types

An enum type has a fixed set of values, written in snake_case. A field of an enum type takes exactly one of them, or, with `+` after its type, one or more, separated by commas, each once, see [SpecificationItem-BR-9](SpecificationItem.md#specificationitem-br-9-the-values-of-the-fields).

- `ExternalSpecKind`: `regulation`, `standard`, `document`, `other`
- `Ending`: `success`, `fail`, `back`
- `VerificationStatus`: `verified`, `not_verified`
- `Verdict`: `pass`, `fail`
- `VerificationMethod`: `inspection`, `analysis`, `demonstration`
- `ItemStatus`: `proposed`, `approved`, `deferred`, `rejected`
- `Operation`: `see`, `change`, `create`, `delete`
- `ChannelKind`: `ui`, `api`, `cli`
