# Normative

The items that state what the product must do, or what it relies on: the [BusinessRules](BusinessRule.md), the [ProductRequirements](ProductRequirement.md) and the [UCRequirements](UCRequirement.md), the [AccessRules](AccessRule.md) with their [grants](Grant.md), and the [Knowledge](Knowledge.md). It is a group of [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing), its subgraph Normative, and no type: no item is a Normative, and no field is typed with it.

Those of the whole product are in `normative/` at the root, a `Grouped<BusinessRule | ProductRequirement | AccessRule | Knowledge>`, told apart by the prefix of their IDs, `BR-`, `R-`, `AR-`, and `KB-`, see `normative` of the [Product](Product.md); the UCRequirements are in their use cases, the grants in their AccessRules, and the rules of an element in its file.
