---
specshub: "0.25"
---

# Kiosk & QR Ordering Platform

An example of a SpecsHub specification, made from a part of [PRD] 1.0: ordering on the open tab of a table, and settling its bill, by table QR, with the online payment methods of two markets as variants. It specifies no real product.

- purpose: A first-party platform for self-ordering at the kiosk and by QR code, integrated natively with the POS and its embedded payment
- background: Restaurant clients use third-party kiosk and QR apps today, which depend on providers outside the company
- benchmarks: The McDonald's kiosk for the kiosk flow; Luckin Coffee for order ahead and pickup
- product_spec_rule_sets: shop

Start with the [overview](.overview.md).

## Contents

- [Overview](.overview.md): the whole specification on one page, written from its files
- [Glossary](glossary.md): the important terms of the specification that its model does not define, by the context they belong to
- [Origins](origins/_index.md): who or what the items of the product come from, its Stakeholders and ExternalSpecs
- [Goals and non-goals](goals/_index.md): A goal is an outcome that the product commits to, and a non-goal one that it does not
- [Actors](actors/_index.md): an actor is someone or something that acts in the use cases of the product: a Role, which people play, or an external system
- [Channels](channels/_index.md): A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API
- [Variations](variations/_index.md): A variation is a dimension along which the product behaves differently, such as the market of a location; its variants are its values, and each item says in which of them it holds
- [Knowledge](knowledge/_index.md): knowledge is a fact that the product relies on but does not enforce, confirmed or only assumed
- [Rules and requirements](normative/_index.md): A business rule is a rule of the business that the product enforces, and a requirement is what the product must do
- [Journeys](journeys/_index.md): A journey is a use case whose steps reach more than one context, each step a use case of its own
- [Contexts](contexts/_index.md): A context is an area of the business with its own language, in which each term has one meaning; it owns its model and its use cases
- [Verification](verification/_index.md): the Scenarios of the requirements of the product, and the Reviews of what no Scenario tests
- [Design](design/_index.md): how the product works, apart from what it does: its design systems, and the design of each of its channels

[PRD]: origins/PRD.md
