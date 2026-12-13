# Architecture

The root [Subsystem](Subsystem.md) of a [ProjectSpecification](ProjectSpecification.md): its components, its subsystems, and its flows, how they interact with each other and with the projects and the systems it uses, the C3 view of C4 for the whole project. It is no file of its own: it is `## Components`, `## Subsystems`, and `## Flows` of the file of its project, and the project has one. Its name, its description, and its path are those of its project, so it writes none of them; each of its subsystems is a part of it, and the rules of a subsystem hold for it as for any other, a flow that crosses the border of a subsystem drawn in it as in a parent ([Subsystem-BR-1](Subsystem.md#subsystem-br-1-a-flow-lives-in-the-smallest-subsystem-that-holds-both-its-ends)).

- extends: [Subsystem](Subsystem.md)

## Fields

| Field         | Written | Meaning                                                                                             |
| ------------- | ------- | --------------------------------------------------------------------------------------------------- |
| `name`        | -       | `Architecture`, always                                                                              |
| `description` | -       | The description of its project                                                                      |
| `path`        | -       | The root of its project, `./`                                                                       |
| `flows` (optional) | section | `## Flows` of the file of its project: as of a [Subsystem](Subsystem.md), with the projects that the project uses, and the external systems, as neighbours; required with two parts or more |

## Rules
