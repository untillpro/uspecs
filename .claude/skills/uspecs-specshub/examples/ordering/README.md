---
specshub: 0.15
---

# Kiosk & QR Ordering Platform

An example of a specshub specification, made from a part of [PRD] 1.0: ordering on the open tab of a table, and settling its bill, by table QR, with the online payment methods of two markets as variants. It specifies no real product.

- purpose: A first-party platform for self-ordering at the kiosk and by QR code, integrated natively with the POS and its embedded payment
- background: Restaurant clients use third-party kiosk and QR apps today, which depend on providers outside the company
- benchmarks: The McDonald's kiosk for the kiosk flow; Luckin Coffee for order ahead and pickup

Start with the [overview](.overview.md).

## Contents

- [Overview](.overview.md): the whole specification on one page, written from its files
- [Glossary](glossary.md): the important terms of the specification that its model does not define, by the context they belong to
- [Origins](origins/README.md): who or what the items of the product come from, its Stakeholders and ExternalSpecs
- [Goals and non-goals](goals/README.md): A goal is an outcome that the product commits to, and a non-goal one that it does not
- [Actors](actors/README.md): an actor is someone or something that acts in the use cases of the product: a Role, which people play, or an external system
- [Channels](channels/README.md): A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API
- [Variations](variations/README.md): A variation is a dimension along which the product behaves differently, such as the market of a location; its variants are its values, and each item says in which of them it holds
- [Rules, requirements, and knowledge](normative/README.md): A business rule is a rule of the business that the product enforces, a requirement is what the product must do, and knowledge is a fact that it relies on but does not enforce
- [Constraints](constraints/README.md): A constraint is a restriction on how the product is designed or built, or on how its screens look and behave, rather than a behaviour of it
- [Journeys](journeys/README.md): A journey is a use case whose steps reach more than one context, each step a use case of its own
- [Contexts](contexts/README.md): A context is an area of the business with its own language, in which each term has one meaning; it owns its model and its use cases
- [Verification](verification/README.md): the Scenarios of the requirements of the product, and the Reviews of what no Scenario tests
- [Design](design/README.md): how the product works, apart from what it does: the design system of its channels, and the design of each

[PRD]: origins/PRD.md
