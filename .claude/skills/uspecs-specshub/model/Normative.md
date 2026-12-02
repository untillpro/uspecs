# Normative

A grouping of the Normative items at product level by topic: the [BusinessRules](BusinessRule.md), the [ProductRequirements](ProductRequirement.md), the [AccessRules](AccessRule.md), and the [Knowledge](Knowledge.md), e.g. the facts about the payment provider, or the requirements of the payment. It is `normative/` at the root, its items told apart by the prefix of their IDs, `BR-`, `R-`, `AR-`, and `KB-`; it can hold other Normatives, its topics, see [BR-25](../rules/BR-25.md), and it is neither a SpecificationItem nor traced.

The Normative items of [Tracing](TraceableItem.md#traceableitem-br-2-links-follow-tracing) are those of this folder, the grants of its AccessRules, and the UCRequirements, which are in their use cases; the rules of an element are in its file.

## Fields

| Field                               | Written | Meaning                                 |
| ----------------------------------- | ------- | --------------------------------------- |
| `rules: BusinessRule*`              | folder  | The rules of the topic, `BR-1.md`       |
| `requirements: ProductRequirement*` | folder  | The requirements of the topic, `R-1.md` |
| `access_rules: AccessRule*`         | folder  | The access rules of the topic, `AR-1.md` |
| `knowledge: Knowledge*`             | folder  | The facts of the topic, `KB-1.md`       |
| `normative: Normative*`             | folder  | The topics below it                     |
