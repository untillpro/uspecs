# Project

A software project of the hub, its specification read into three parts, as the tree opens it: its Architecture, the project as its root subsystem; its Scope, the files it is; and its Rules, what holds for its code.

- status: approved
- type: Entity
- identity: its ID, the name of its folder, within its hub
- owner: [`Hub`]
- fields:
  - id: string(255), e.g. `uspecs3`
  - description: text(1000)
  - scope: its files
    - root: string(255), its folder in its repository, e.g. `./`
    - patterns*: string(255), the lines of `## Scope`, as a `.gitignore` reads them; none for the whole root
  - architecture: the root subsystem
    - components*: [`Component`]
    - subsystems*: [`Subsystem`], those of `## Subsystems`
    - flows?: text(10000), the diagram of `## Flows`
  - rule_sets*: [`RuleSet`], those of the Library that hold for it, `default` of each kind first, then those it names
  - own_rules?: [`RuleSet`], its own, the folder `code-rules/` of its specification

## Rules

### Project-BR-1: A link names the rule set by its path

Under Rules of a project, each rule set of the Library that holds for it is a link named by its path in the Library, such as `code-rules/default` or `code-rules/python`, so that two rule sets of one name and two kinds are told apart; a link to a rule set whose folder does not exist is not shown; its own topics and rules follow, and the count of Rules is that of its own rules alone.

- upstreams:
  - [Maxim]
- status: approved

A rule is in one place in the tree, its rule set: a link opens the rule set where it lives, so that the rows of a rule never repeat under each project that it holds for.

[`Hub`]: Hub.md
[`Component`]: Component.md
[`Subsystem`]: Subsystem.md
[`RuleSet`]: RuleSet.md
[Maxim]: ../../../origins/Maxim.md
