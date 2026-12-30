# TargetGroup

A group of people that the product is for, described without the product, e.g. `OnlineShoppers`, "People who buy online", see [Target group](../glossary.md#target-group). A goal or a requirement that they want names it as an upstream, and so does a non-goal, what they want and the product declines.

- extends: [Origin](Origin.md)

What they want is in its description, in prose; each want that matters is an item that names the group: an outcome or an impact is a [ProductGoal](ProductGoal.md), and a feature a [ProductRequirement](ProductRequirement.md), which names the goal behind it too. A [Role](Role.md) differs: it is the people who use the product in one way, so it is known only once the product is designed.

## Rules

### TargetGroup-BR-1: It is described without the product

A TargetGroup is described by who its people are and what they want, not by how they use the product, as it is chosen before the product is designed, and what it wants is there whether or not the product exists.

- checked_by: agent
- violation: `Users`, "People who use the app to order"
- fix: `OnlineShoppers`, "People who buy goods from online shops. They want to find what they need, pay, and be done"
