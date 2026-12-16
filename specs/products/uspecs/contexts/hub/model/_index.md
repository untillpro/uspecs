# Model

The terms of the language of this context, which its use cases act on.

## Items

| ID               | Type        | Definition                                                                                                                                                                                                                                                                                                        |
| ---------------- | ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Component`]    | ValueObject | A component of the code of a project, as C4 has it, a line of `## Components` of its subsystem: its name, its paths, and what it does; never a file of the specification, but a page of its own in the window, with the folders and the files of its paths.                                                       |
| [`Deliverable`]  | Entity      | What is delivered and runs, or is installed, such as a desktop app or a server, a file of the deliverables of the hub, built from its projects.                                                                                                                                                                   |
| [`Group`]        | Entity      | A group of the items of a product, as the tree shows it: a collection, such as `actors/`, a topic, such as `actors/guests/`, or a Context, with its collections.                                                                                                                                                  |
| [`Hub`]          | Entity      | The specifications that a window opens, shown whole: its products, its Library, its deliverables, and its projects, as `.specshub/hub.yml` of a specifications hub names them; or a folder of products, or one product, a hub of its products alone.                                                              |
| [`Item`]         | Entity      | An item of a product, of any kind of the format, such as a goal, an actor, an entity, a use case, a path, a step, or a Scenario, with its ID, its name, and its status as the files of the product write them.                                                                                                    |
| [`Library`]      | Entity      | What the products and the projects of a specifications hub share: its design systems, and its rule sets of three kinds, of product specifications, of project specifications, and of code, each kind with its `default`, which holds for every product or project of its kind.                                    |
| [`OpenQuestion`] | ValueObject | A question of an item, or of a term of the glossary, that is not answered yet, a mark in its text, as the format writes it, with who answers it and the kind of the semantic problem it asks about.                                                                                                               |
| [`Problem`]      | ValueObject | What uspecsui finds wrong in the files of a product, as `uspecs.py` reports it.                                                                                                                                                                                                                                   |
| [`Product`]      | Entity      | A specification in a folder of a hub, read into its model: a folder whose `README.md` is a Product of the format, next to one folder of its collections at least, such as `goals/` or `contexts/`.                                                                                                                |
| [`Project`]      | Entity      | A software project of the hub, its specification read into three parts: its Architecture, the project as its root subsystem; its Scope, the files it is, which the tree shows under its components, and those at its root under its Architecture; and its Rules, what holds for its code.                         |
| [`Rule`]         | ValueObject | A rule of a rule set, a heading of the file of its topic: its ID, a series per rule set, its statement, and when it applies, how it is broken, and how it is fixed.                                                                                                                                               |
| [`RuleSet`]      | Entity      | A set of rules that agents follow, a folder of a file per topic, each topic a heading in the outline of its rules: of the Library, which a product or a project takes by its name, or `default`, which holds for all of its kind; or of a project alone, its own.                                                 |
| [`Subsystem`]    | ValueObject | A part of a project, recursive, as the C3 view of C4 has it: its components, its subsystems, and the flows between them; a file, linked by the line of its parent, or, in a hub before 0.26, that line alone; a row of the tree, under the Architecture of its project or under its subsystem, as a component is. |
| [`Term`]         | ValueObject | A term of the glossary of a specification, under its section, with its entry, as the format writes it; it is no item.                                                                                                                                                                                             |

[`Component`]: Component.md
[`Deliverable`]: Deliverable.md
[`Group`]: Group.md
[`Hub`]: Hub.md
[`Item`]: Item.md
[`Library`]: Library.md
[`OpenQuestion`]: OpenQuestion.md
[`Problem`]: Problem.md
[`Product`]: Product.md
[`Project`]: Project.md
[`Rule`]: Rule.md
[`RuleSet`]: RuleSet.md
[`Subsystem`]: Subsystem.md
[`Term`]: Term.md
