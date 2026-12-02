# Group

A group of the items of a product, as the tree shows it: a collection, such as `actors/`, a topic, such as `actors/guests/`, or a Context, with its collections.

- status: approved
- type: Entity
- identity: its product and its path in it, e.g. `shop:actors/guests` or `shop:contexts/payment`
- owner: [`Product`]
- fields:
  - groups*: [`Group`], its topics, or the collections of a Context
  - items*: [`Item`]

[`Product`]: Product.md
[`Group`]: Group.md
[`Item`]: Item.md
