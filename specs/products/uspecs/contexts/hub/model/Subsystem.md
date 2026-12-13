# Subsystem

A part of a project, recursive, as the C3 view of C4 has it: its components, its subsystems, and the flows between them; a line of its parent until it has subsystems or flows of its own, then a file; a row of the tree, under the Architecture of its project or under its subsystem, as a component is.

- status: approved
- type: ValueObject
- fields:
  - name: string(255), e.g. `Printing`
  - path: string(255), its folder, from the root of the project
  - components*: [`Component`]
  - subsystems*: [`Subsystem`]
  - flows?: text(10000), the diagram of `## Flows`

[`Component`]: Component.md
[`Subsystem`]: Subsystem.md
