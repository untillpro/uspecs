# Tree

The tree of the hub, in the side bar, for the specification open: its sections, which of its rows are open, and its search.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - closed*: one of `Products`, `Library`, `Deliverables`, `Projects`, the sections folded
  - open*: [`Product`] | [`Group`] | [`RuleSet`] | [`Project`], the rows that are open, with the topics of a rule set, and the parts of a project, its Architecture, its Components and Subsystems, its Scope, its folders, and its Rules
  - search: what it searches, the same whichever workset is shown
    - by: one of `Names`, `Contents`; `Names` at first
    - names: string(255), the text of Names, which filters the tree
    - contents: string(255), the text of Contents

The page last left in each product is gone with the switch of the product shown, [UC-7](../uc/UC-7.md): the tree shows the hub whole.

[`Product`]: ../../hub/model/Product.md
[`Group`]: ../../hub/model/Group.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`Project`]: ../../hub/model/Project.md
