# Workset

A named list of items and groups, made of the starred ones, which the tree shows in place while it is shown.

- status: approved
- type: Entity
- identity: its name, within the specification open
- fields:
  - name: string(255), as typed
  - place: one of `Bar`, `Menu`, the bar of the tree or its menu Worksets, in their order there
  - items*: [`Item`], by their keys, of any product of the hub
  - groups*: [`Product`] | [`Group`], each whole
  - others*: [`Deliverable`] | [`Repository`] | [`Project`] | [`RuleSet`], by their keys, a repository whole, and the rules of a rule set and the components of a [`DesignSystem`] by theirs; and the sections of the hub, as [`Starred`] has them, each whole
  - shown: bool, whether the tree shows it; one at most is

A workset keeps only its list: not the search, Starred only, or which groups are open. Worksets replace the views of `0.3.0`.

## Rules

### Workset-BR-1: One workset per name

No two worksets of a specification have the same name: a workset saved with the name of another replaces it.

- upstreams:
  - [USPECSUI]
    - part: src/state.rs, store
- status: approved

[`Item`]: ../../hub/model/Item.md
[`Product`]: ../../hub/model/Product.md
[`Group`]: ../../hub/model/Group.md
[`Deliverable`]: ../../hub/model/Deliverable.md
[`Repository`]: ../../hub/model/Repository.md
[`Project`]: ../../hub/model/Project.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`DesignSystem`]: ../../hub/model/DesignSystem.md
[`Starred`]: Starred.md
[USPECSUI]: ../../../origins/USPECSUI.md
