# Starred

The one set of stars of the specification open: the items and the groups starred, and whether the tree shows only them.

- status: approved
- type: Entity
- identity: one per specification open
- fields:
  - items*: [`Item`], by their keys, of any product of the hub
  - groups*: [`Product`] | [`Group`], each whole, with the items it gets later
  - others*: [`Deliverable`] | [`Repository`] | [`Project`] | [`RuleSet`], by their keys, a repository whole, with the projects it gets later, and the rules of a rule set and the components of a [`DesignSystem`] by theirs; and the sections of the hub, Products, the Library, Deliverables, and Projects, each whole, with what it gets later
  - only: bool, whether the tree shows only what is starred

The tree shows the stars of the hub whole; those of anything that went, an item, a group, a product, a deliverable, a repository, a project, or a rule set, stay, as what a workset lists does, and come back with it; a placeholder of the Library cannot be starred. The star of a Context stars its group.

[`Item`]: ../../hub/model/Item.md
[`Product`]: ../../hub/model/Product.md
[`Group`]: ../../hub/model/Group.md
[`Deliverable`]: ../../hub/model/Deliverable.md
[`Repository`]: ../../hub/model/Repository.md
[`Project`]: ../../hub/model/Project.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`DesignSystem`]: ../../hub/model/DesignSystem.md
