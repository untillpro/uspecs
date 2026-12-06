# Model

The terms of the language of this context, which its use cases act on.

## Items

| ID               | Type        | Definition                                                                                                                                                                                                     |
| ---------------- | ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Group`]        | Entity      | A group of the items of a product, as the tree shows it: a collection, such as `actors/`, a topic, such as `actors/guests/`, or a Context, with its collections.                                               |
| [`Hub`]          | Entity      | The folder of products that a window opens, and the products in it, which the window shows one at a time: the folder opened, its `products/`, or its `specs/products/`; or one product, a hub of one.          |
| [`Item`]         | Entity      | An item of a product, of any kind of the format, such as a goal, an actor, an entity, a use case, a path, a step, or a Scenario, with its ID, its name, and its status as the files of the product write them. |
| [`OpenQuestion`] | ValueObject | A question of an item that is not answered yet, a mark in its text, as the format writes it, with who answers it.                                                                                              |
| [`Problem`]      | ValueObject | What uspecsui finds wrong in the files of a product, as `check.py` reports it.                                                                                                                                 |
| [`Product`]      | Entity      | A specification in a folder of a hub, read into its model: a folder whose `README.md` is a Product of the format, next to one folder of its collections at least, such as `goals/` or `contexts/`.             |
| [`Term`]         | ValueObject | A term of the glossary of a specification, under its section, with its entry, as the format writes it; it is no item.                                                                                          |

[`Group`]: Group.md
[`Hub`]: Hub.md
[`Item`]: Item.md
[`OpenQuestion`]: OpenQuestion.md
[`Problem`]: Problem.md
[`Product`]: Product.md
[`Term`]: Term.md
