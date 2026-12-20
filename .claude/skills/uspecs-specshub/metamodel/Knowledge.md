# Knowledge

A fact that the product relies on but does not enforce, confirmed or only assumed, e.g. "The payment provider allows Tap to Pay on an unattended kiosk", or "The kitchen screens of both POS systems report Ready through the API". It is sourced by an Origin, and applies at the behaviours and the Normative items that rely on it, e.g. a rule that computes from what an external system reports. It is in `knowledge/` at the root, a `Grouped<Knowledge>`, see `knowledge` of the [ProductSpecification](ProductSpecification.md), and is no Normative item, as the product does not enforce it: after Jackson and Zave, what holds in the world is kept apart from what is wanted of it.

Its description states the fact. Its status says whether the fact holds: `proposed` while it is only assumed, `approved` once someone confirms it, and `rejected` when it turns out false; the items that relied on a rejected fact are revised, see [SpecificationItem-BR-13](SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself).

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                           | Written | Meaning                                                                           |
| ------------------------------- | ------- | --------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional) | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere |

## Rules

### Knowledge-BR-1: It applies at every behaviour or requirement that relies on it

A Knowledge item applies at every behaviour or requirement that relies on it.

- checked_by: agent
- violation: R-POS-17 relies on the ready status of the kitchen screens, and has no upstream KB-5
- fix: `[KB-5]` in the upstreams of R-POS-17

### Knowledge-BR-2: The product does not enforce it

The product does not enforce a Knowledge item: unlike a BusinessRule, it is never stated as the enforcement in a step.

- checked_by: agent
- violation: "System checks that the payment provider allows Tap to Pay ([KB-4])"
- fix: a step that relies on the fact, e.g. "KioskGuest pays by Tap to Pay ([KB-4])"

### Knowledge-BR-3: It is never deferred

A Knowledge item is never deferred: a fact does not wait for a later version; it is assumed, confirmed, or refuted.

- checked_by: tool
- violation: `- status: deferred` in KB-5
- fix: `- status: proposed` while it is assumed
