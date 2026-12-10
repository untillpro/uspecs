# Library

What the products and the projects of a workspace share: its design systems, and its rule sets of three kinds, of product specifications, of project specifications, and of code, each kind with its `default`, which holds for every product or project of its kind.

- status: approved
- type: Entity
- identity: one per hub, its folder, `library:` of `specshub.yml`, `specs/library` by default
- owner: [`Hub`]
- fields:
  - folder: string(255), its path from the root of the workspace
  - design_systems*: string(255), the names of its design systems, each a folder of `design-systems/`, which a product names by `- ds:` of its design
  - rule_sets*: [`RuleSet`], of each kind, `default` first

## Rules

### Library-BR-1: Its kinds and their defaults, always

The Library shows its four kinds, Design systems, Product specification rule sets, Project specification rule sets, and Code rule sets, in that order, whatever its folder holds; and under each kind of rule set its `default`, which holds for all, a placeholder while its folder does not exist, which says that its first rule makes it.

- upstreams:
  - [Maxim]
- status: approved

A placeholder is no rule set: it has no rules, the search does not find it, and it cannot be starred or put in a workset.

[`Hub`]: Hub.md
[`RuleSet`]: RuleSet.md
[Maxim]: ../../../origins/Maxim.md
