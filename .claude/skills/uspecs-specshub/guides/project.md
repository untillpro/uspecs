# Project

Write the specification of a software project, keep it current as its code changes, and work in its code by it. A project specification is the index of the project for whoever develops it, an agent first, brief ([ProjectSpecification](../metamodel/ProjectSpecification.md)); the format is in [Project specification](../format/hub.md#project-specification).

The person is a developer, and the code is the first source: read what the code says, and ask only what it does not, such as who owns the project, why a part is there, or a rule the code does not show.

## Before writing

- Get what you need in a few calls ([What to read](../SKILL.md#what-to-read)): `uspecs.py metamodel ProjectSpecification` for its fields and rules
- The hub is the folder with `.specshub/hub.yml`, its root; the project goes in a folder that `projects:` of it names, `<ID>/<ID>.md`, its ID in kebab-case, see [Root](../format/hub.md#root)
- `uspecs.py repos <hub>` lists the repositories, how each is mounted, and the projects in each; `uspecs.py mount <hub>` mounts those that are not, so that the checks that read the code run; `uspecs.py repos <hub> <name>` lists the folders of a repository that no project covers, where a new project usually is
- A project is a software project, as a Go module or a web app is, not a repository: one repository may hold several, each with its root and its scope

## Write it

Go through it in this order, and run the [checker](../SKILL.md#verify) after each part:

1. Its ID, a sentence of what it is for, `root`, `read_at`, the commit of its repository that you read, `git -C <root> rev-parse --short HEAD`, a commit that holds the code it describes, so set after that code is committed when the specification is in the same repository, `stack`, with no versions, and `owner`, who answers for it, which you ask; `docs` only when another project holds its documentation
2. `## Scope`: the files under its root that are its own; a project nested in its root is left out with `!`, as a file is in one project at most ([ProjectSpecification-BR-2](../metamodel/ProjectSpecification.md#projectspecification-br-2-a-file-is-in-one-project-at-most)); its tests and the docs next to its code are its own
3. `## Requires`, `## Commands`, and `## Checks`, from what the project runs: its CI workflows, its Makefile or task runner, and its package files; the checks in the order that every change passes them, the fast first, each with the files that trigger it; run `uspecs.py run <hub> <project>` until they pass, and ask before writing one that fails today ([ProjectSpecification-BR-5](../metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass))
4. `## Components` and `## Subsystems`, from its folders, its entry points, and how they call each other: a line each, its name, its paths in backticks, and what it does; every folder of the scope in a component or a subsystem, the files right at the root aside ([ProjectSpecification-BR-6](../metamodel/ProjectSpecification.md#projectspecification-br-6-its-components-cover-its-scope)), and in each line only what one search of the code would not give, a part whose name and folder say it all in a short line ([Subsystem-BR-3](../metamodel/Subsystem.md#subsystem-br-3-only-what-a-search-would-not-find)); a part whose code holds two or more parts with responsibilities of their own is a subsystem, not a component, and a component one unit of code with one responsibility behind one entry point ([Subsystem-BR-7](../metamodel/Subsystem.md#subsystem-br-7-a-part-with-parts-of-its-own-is-a-subsystem)); a subsystem gets a file of its own once it has subsystems or flows of its own; confirm the parts with the person, as the code shows what is there, not always why
5. Write `## Flows` for every project and subsystem with two or more parts: first its principle, then the interactions a newcomer needs to find their way, from sender to receiver. Do not try to draw every call; draw every part, one arrow per direction between two parts; a part with arrows to more than 4 other parts and to more than a third of them gets a diagram of its own, `### <name>`, its arrows out of the main one ([Subsystem-BR-8](../metamodel/Subsystem.md#subsystem-br-8-a-foundation-part-has-a-diagram-of-its-own)) ([Subsystem-BR-4](../metamodel/Subsystem.md#subsystem-br-4-parts-that-interact-have-flows), [Subsystem-BR-5](../metamodel/Subsystem.md#subsystem-br-5-the-flows-state-their-principle), [Subsystem-BR-6](../metamodel/Subsystem.md#subsystem-br-6-an-arrow-is-an-interaction-of-the-code)); a flow is drawn in the smallest subsystem that holds both its ends, and one that crosses the border of a subsystem at both levels, to the subsystem in its parent and to its part in the subsystem ([Subsystem-BR-1](../metamodel/Subsystem.md#subsystem-br-1-a-flow-lives-in-the-smallest-subsystem-that-holds-both-its-ends))
6. `## Exposes` and `## Uses`: what other projects or systems call of it, with the file that defines each interface, and what it calls of them, a project of the hub linked, an external system marked `(external)` ([ProjectSpecification-BR-4](../metamodel/ProjectSpecification.md#projectspecification-br-4-it-uses-projects-of-the-hub))
7. Its rules: the rule set `default` of each kind holds without being named ([LibrarySpecification-BR-4](../metamodel/LibrarySpecification.md#libraryspecification-br-4-default-holds-for-all)); name the rule sets of the [Library](../format/hub.md#library) that fit its stack in `code_rule_sets` and `project_spec_rule_sets`; its own rules, those that hold for it alone, in `code-rules/`, each saying when it applies ([AgentRule-BR-2](../metamodel/AgentRule.md#agentrule-br-2-it-says-when-it-applies)), its IDs reserved, see [Reserve IDs](../SKILL.md#reserve-ids)
8. `## Issues`: a file of `issues/` for each problem found that is not fixed now, with one `// TODO(<who>):`, who decides it ([Issue-BR-1](../metamodel/Issue.md#issue-br-1-an-issue-carries-one-todo))

A project links no deliverable and no product: the deliverable it builds names it in `built_from` or `built_by` ([SpecificationsHub-BR-4](../metamodel/SpecificationsHub.md#specificationshub-br-4-each-level-links-the-one-under-it-alone)).

## Keep it current

- A change of the code that makes a line wrong changes the line in the same change: a folder renamed, a part added or removed, a tool or a check added, an interface changed; the checker reports a path that no longer exists when the code is there ([ProjectSpecification-BR-3](../metamodel/ProjectSpecification.md#projectspecification-br-3-its-paths-are-in-its-scope))
- An issue fixed: its file and its line removed
- While its code may change outside its specification, `uspecs.py drift <hub> [project...]` lists each component, and each subsystem with no file of its own, whose files changed in the commits since `read_at`, with the count of files, and the files that no part names; changes not committed are not counted; it exits 1 when it cannot compare a project, its root not mounted or `read_at` not an ancestor of HEAD; read each again, bring its lines up to date, and only once every part it lists is read move `read_at` to the commit read, as it says that the whole specification holds at that commit; it is transitional, and goes once every change of the project goes through its specification first
- A line that a search now gives, or that no longer helps, is removed rather than kept up to date

## While coding in it

- Before a change, read the project: its file, the line of the component that the change touches, and the subsystem it is in, if any; keep the change in the paths of that component, or say why it leaves them
- `uspecs.py rules <project>` gives the approved rules that hold for it, a line each; `uspecs.py rules <project> <rule set>/<ID>...` those that the change meets, in full, e.g. `security/CR-1`
- A change that touches several repositories starts with `uspecs.py branch <hub> <branch>`, then `uspecs.py branch <hub> <branch> <repo>...` in the worktree it makes, the name of the branch given by the person
- A change is done when `uspecs.py run <hub>` passes: the checks of every project that its files touch ([ProjectSpecification-BR-5](../metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass))
- Then keep the project current, as above, in the same change
