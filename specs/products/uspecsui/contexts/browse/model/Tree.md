# Tree

The tree of the product shown, in the side bar, for the specification open: which of its groups are open, its search, and the page last left in each product.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - open*: [`Group`], the groups that are open
  - search: what it searches, the same whichever workset is shown
    - by: one of `Names`, `Contents`; `Names` at first
    - names: string(255), the text of Names, which filters the tree
    - contents: string(255), the text of Contents
  - left*: the page last left in each product, which a switch to the product opens
    - product: [`Product`]
    - page: [`Product`] | [`Item`] | [`Group`]
    - scroll: decimal, in pixels of the page

[`Group`]: ../../hub/model/Group.md
[`Product`]: ../../hub/model/Product.md
[`Item`]: ../../hub/model/Item.md
