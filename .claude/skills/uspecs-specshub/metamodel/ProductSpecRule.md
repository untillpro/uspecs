# ProductSpecRule

A [AgentRule](AgentRule.md) about the specification of a product, `PSR-n`, which an agent applies when it writes a product specification and checks when it reads one, e.g. who an open question names. It is in a rule set of `product-spec-rules/` of the [Library](LibrarySpecification.md), which a product takes by naming it in `product_spec_rule_sets:` of its `_index.md`, or in `spec-rules/` at the root of the product, its own.

- extends: [AgentRule](AgentRule.md)

## Fields

| Field | Written | Meaning                                  |
| ----- | ------- | ---------------------------------------- |
| `id`  | heading | `PSR-<n>`, e.g. `PSR-1`, cited `shop/PSR-1` |

## Rules
