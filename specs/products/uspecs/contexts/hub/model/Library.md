# Library

What the products and the projects of a specifications hub share: its design systems, and its rule sets of three kinds, of product specifications, of project specifications, and of code, each kind with its `default`, which holds for every product or project of its kind.

- status: approved
- type: Entity
- identity: one per hub, its folder, `library:` of `hub.yml`, `specs/library` by default
- owner: [`Hub`]
- fields:
  - folder: string(255), its path from the root of the specifications hub
  - design_systems*: [`DesignSystem`], each a folder of `design-systems/`, which a product names by `- ds:` of its design
  - rule_sets*: [`RuleSet`], of each kind, `default` first
  - origins*: [`Item`], the Stakeholders who own the projects of the hub, and what the design systems are read from

## Rules

### Library-BR-1: Its kinds and their defaults, always

The Library shows its four kinds, Design systems, Product specification rule sets, Project specification rule sets, and Code rule sets, in that order, whatever its folder holds; and under each kind of rule set its `default`, which holds for all, a placeholder while its folder does not exist, which says that its first rule makes it; then Origins, the origins of the Library, only when it has any.

- upstreams:
  - [Maxim]
- status: approved

A placeholder is no rule set: it has no rules, the search does not find it, and it cannot be starred or put in a workset.

### Library-BR-2: What is taken from the Library is a link of the page that takes it

What a product or a project takes from the Library, a rule set, `default` of its kind with those it names, or a design system, is a link to it on the page of what takes it, the same for both, and never a row of the tree, in a row of fields named by what it lists, Library rule sets or Library design systems: Library rule sets among the Rules of the page of a project and in the fields of the Product page, and Library design systems, its `- ds:`, on the page of the design of a product. The link has the icon of a link and a tooltip that says what it is and what a click does, e.g. `The rule set code-rules/python of the Library: a click opens it there`, and a click opens its page in the Library; a design system of the product's own keeps the icon of a design system. A rule set with no rules is not listed, as it holds nothing for what takes it.

- upstreams:
  - [Maxim]
- status: approved

A rule set or a design system of the Library lives in one place, the Library, its rows in the tree there alone, and a specification only points at it from its page, so that its rows never repeat under every product and project that takes it, and the tree of a specification holds what is its own.

[`Hub`]: Hub.md
[`DesignSystem`]: DesignSystem.md
[`RuleSet`]: RuleSet.md
[`Item`]: Item.md
[Maxim]: ../../../origins/Maxim.md
