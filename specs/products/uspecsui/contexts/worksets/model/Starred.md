# Starred

The one set of stars of the specification open: the items and the groups starred, and whether the tree shows only them.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - items*: [`Item`], by their keys, of any product of the hub
  - groups*: [`Product`] | [`Group`], each whole, with the items it gets later
  - only: bool, whether the tree shows only what is starred

The tree shows the stars of the product shown; those of a product that went stay, and come back with it. The star of a Context stars its group.

[`Item`]: ../../hub/model/Item.md
[`Product`]: ../../hub/model/Product.md
[`Group`]: ../../hub/model/Group.md
