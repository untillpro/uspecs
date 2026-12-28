# Tree

The tree of the hub, in the side bar, for the specification open: its sections, which of its rows are open, and its search.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - closed*: one of `Products`, `Library`, `Deliverables`, `Projects`, the sections folded
  - open*: [`Product`] | [`Group`] | [`RuleSet`] | [`DesignSystem`] | [`Repository`] | [`Project`] | [`Item`], the rows that are open, with the topics of a rule set, and those of a project, its Architecture, its components and its subsystems, their folders, and its Rules; an element of a model with others under it is open at first, until it is closed
  - search: what it searches, the same whichever workset is shown
    - by: one of `Names`, `Contents`; `Names` at first
    - names: string(255), the text of Names, which filters the tree
    - contents: string(255), the text of Contents

The page last left in each product is gone with the switch of the product shown, [UC-7](../uc/UC-7.md): the tree shows the hub whole.

[`Product`]: ../../hub/model/Product.md
[`Group`]: ../../hub/model/Group.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`DesignSystem`]: ../../hub/model/DesignSystem.md
[`Repository`]: ../../hub/model/Repository.md
[`Project`]: ../../hub/model/Project.md
[`Item`]: ../../hub/model/Item.md
