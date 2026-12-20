# Context

A boundary within which one model and its language are consistent: every term inside it has exactly one meaning. Contexts form a flat list, and each one owns the model elements and the use cases whose home context it is. Value types that several contexts use alike, and whose meaning none of them defines, are in the [Model](Model.md) of the product.

A context exposes the elements of its model that other contexts may link, and only those: its Entities, which they refer to and read, and its value types, which they adopt as they are. The context map of the overview is drawn from them, in two graphs: the exposed entities, which DDD would serve by an Open Host Service or a Customer/Supplier relationship, a choice for the technical design; and the Conformist value types, where the downstream conforms to the language of the upstream. A context that more than 4 other contexts link is a foundation context: its arrows are in two diagrams of its own, one per graph, and not in the two graphs, so that they show how the other contexts depend on one another; it is a candidate for an Open Host Service. The arrows of mutually dependent contexts are in red ([Context-BR-10](#context-br-10-a-mutual-dependency-of-two-contexts-is-kept-knowingly-or-dropped)). The field is named after the `exposedAggregates` of Context Mapper.

- extends: [LanguageItem](LanguageItem.md)

## Fields

| Field                     | Written | Meaning                                                                                                                                                      |
| ------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `applies_in: Scope+` (optional) | bullet | The variants where this part of the product exists, see [Variation](Variation.md); its use cases hold there only, see [Context-BR-11](#context-br-11-its-use-cases-hold-only-within-its-scope); none means everywhere |
| `exposes: ModelElement*`  | bullet  | The elements of its model that other contexts may link, of any type, as a list of links, see [Context-BR-8](#context-br-8-it-links-of-another-context-only-what-that-context-exposes) |
| `model: Grouped<ModelElement>` | folder | The terms of its language, i.e. its glossary, see [ModelElement](ModelElement.md) and [Grouped](Grouped.md)                                          |
| `uc: Grouped<UseCase>`    | folder  | The use cases listed under it, whose home context it is                                                                                                      |
| `verification: Grouped<Feature>` | folder | The Features of the Scenarios of its use cases, `.feature` files, see [Feature](Feature.md)                                                         |

Where the data of a context comes from, and where it goes, is said by its requirements and its steps, e.g. "The whole catalog is read from the POS", and the re-sync of the catalog; the model has no field for it.

## Rules

### Context-BR-1: Its title is its folder

The `#` title of a context is its ID, the name of its folder, e.g. `# payments` in `contexts/payments/_index.md`.

- checked_by: tool
- violation: `# Payments` in `contexts/payments/_index.md`
- fix: `# payments`

### Context-BR-2: Its ID is a noun for the area of the business

Its ID is a noun for the area of the business, e.g. `payments`.

- checked_by: agent
- violation: `pay-the-bill`
- fix: `payments`

### Context-BR-3: A term belongs to one context

Each ModelElement belongs to exactly one context, or to the model of the product; the same term in two contexts means two elements, referred to by their qualified IDs, e.g. `ordering/Order` and `fulfilment/Order`.

- checked_by: agent
- violation: one `Order` that both `ordering` and `fulfilment` change
- fix: an `Order` in each context, each with the fields that context needs

### Context-BR-4: Contexts do not nest

Contexts don't nest.

- checked_by: agent
- violation: `contexts/payments/tips/`
- fix: `contexts/tips/`, or the elements of tips in `payments`

### Context-BR-5: It refers to an element of another context by its ID only

A context refers to an element of another context only by its ID.

- checked_by: agent
- violation: a use case of `fulfilment` that restates the fields of `ordering/Order`
- fix: a link to [`ordering/Order`]

### Context-BR-6: A term has one meaning in it

A term of a context has one meaning; a term that starts meaning two things splits the context.

- checked_by: agent
- violation: `Order` of `ordering` meaning both the cart of the guest and the ticket in the kitchen
- fix: two contexts, `ordering` with the cart and `fulfilment` with the ticket

### Context-BR-7: No two contexts share one language

No two contexts share one language: two contexts whose terms mean the same are one context.

- checked_by: agent
- violation: `orders` and `ordering`, with the same elements and the same meanings
- fix: merge them into `ordering`

### Context-BR-8: It links of another context only what that context exposes

A context links an element of another context only when that context exposes it, in its model, its use cases, and everywhere else in its folder, descriptions too. The elements of the [Model](Model.md) of the product need no exposing, and an item at product level, such as a BusinessRule or a Journey, links any element.

- checked_by: tool
- violation: "the [`PickupQRCode`]" in `QRCode` of `venue`, and `fulfilment` does not expose `PickupQRCode`
- fix: the sentence in `fulfilment`, as `PickupQRCode` says it already; or `PickupQRCode` in the `exposes` of `fulfilment`, when `venue` needs it

### Context-BR-9: What it exposes is its own, and used

Each element that a context exposes is an element of its model, and another context links it; a link from an item at product level does not count.

- checked_by: tool
- violation: `` - exposes: [`PickupQRCode`] `` in `fulfilment`, which no other context links
- fix: `PickupQRCode` out of `exposes`

### Context-BR-10: A mutual dependency of two contexts is kept knowingly, or dropped

Two contexts that each link what the other exposes are mutually dependent: a dependency to keep, where the business needs it, such as `ordering`, which places a cart once `payment` has paid for it; or to drop, by moving what one of them says to the other. The overview lists them, with what each uses of the other and the items that link it, which show where to break the loop and which direction costs less; and it draws their arrows in red where the arrow back is in the same graph, and everywhere when no graph has both.

- checked_by: agent
- violation: `venue` and `ordering` mutually dependent through "A [`Cart`] that is open when the kitchen closes can no longer be placed" in `KitchenClose` of `venue`
- fix: the sentence in `Cart` of `ordering`, which links the [`KitchenClose`] of `venue`

### Context-BR-11: Its use cases hold only within its scope

A use case of a context scoped to variants holds only within its scope: without an `applies_in` of its own, in all the variants of the context; with one, in those it names, which are within them, counting the variants of a group and the regions within a variant; the same for an extension and a UCRequirement of the use case. For a variation that the context does not name, they may name any of its variants. The elements of its model have no `applies_in`: they exist where the context does.

- checked_by: tool
- violation: ``applies_in: [`Market`] `Portugal` `` on a use case of the context `fiscal`, scoped to ``[`Market`] `Austria` ``
- fix: move the use case to a context that holds in Portugal, or scope `fiscal` to both
