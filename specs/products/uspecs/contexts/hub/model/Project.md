# Project

A software project of the hub, its specification read into three parts: its Architecture, the project as its root subsystem; its Scope, the files it is, which the tree shows under its components, and those at its root under its Architecture; and its Rules, what holds for its code.

- status: approved
- type: Entity
- identity: its ID, the name of its folder, within its hub
- owner: [`Hub`]
- fields:
  - id: string(255), e.g. `uspecs3`
  - description: text(1000)
  - repository: [`Repository`], the one its root is in ([Repository-BR-1])
  - url?: string(2000), the web page of its root in its repository, on the default branch, e.g. `https://github.com/acme/kitchen/tree/main/web`, or that of the repository when its root is the whole of it; none when its repository has none, or is neither on GitHub nor on GitLab
  - scope: its files
    - root: string(255), its folder in its repository, e.g. `./`
    - patterns*: string(255), the lines of `## Scope`, as a `.gitignore` reads them; none for the whole root
  - architecture: the root subsystem
    - components*: [`Component`]
    - subsystems*: [`Subsystem`], those of `## Subsystems`
    - flows?: text(10000), the diagram of `## Flows`
  - owner: [`Item`], the Stakeholder of the Library who answers for it, and for each part that no other owns
  - part_owners*: those who own some of its parts
    - person: [`Item`], a Stakeholder of the Library, other than its owner
    - responsibility: text(1000), what they answer for
    - components*: [`Component`]
    - subsystems*: [`Subsystem`]
  - rule_sets*: [`RuleSet`], those of the Library that hold for it, `default` of each kind first, then those it names
  - own_rules?: [`RuleSet`], its own, the folder `code-rules/` of its specification
  - issues*: [`Issue`], the known problems of its code, the files of its `issues/`, in the order of their IDs

## Rules

### Project-BR-1: A link names the rule set by its path

Under Rules of the page of a project, each rule set of the Library that holds for it is a link named by its path in the Library, such as `code-rules/default` or `code-rules/python`, so that two rule sets of one name and two kinds are told apart, as [Library-BR-2] has every link to the Library; a rule set whose folder does not exist, or that has no rules, is not listed. Under Rules in the tree are its own topics and rules alone, and the count of Rules is that of its own rules.

- upstreams:
  - [Maxim]
- status: approved

A rule is in one place in the tree, its rule set: a link of the page opens the rule set where it lives, so that the rows of a rule never repeat under each project that it holds for.

[`Hub`]: Hub.md
[`Repository`]: Repository.md
[Repository-BR-1]: Repository.md#repository-br-1-the-repository-of-a-project-is-where-its-root-is
[`Component`]: Component.md
[`Subsystem`]: Subsystem.md
[`Item`]: Item.md
[`RuleSet`]: RuleSet.md
[`Issue`]: Issue.md
[Library-BR-2]: Library.md#library-br-2-what-is-taken-from-the-library-is-a-link-of-the-page-that-takes-it
[Maxim]: ../../../origins/Maxim.md
