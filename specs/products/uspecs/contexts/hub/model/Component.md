# Component

A component of the code of a project, as C4 has it, a line of `## Components` of its subsystem: its name, its paths, and what it does; never a file of the specification, but a page of its own in the window, with the folders and the files of its paths.

- status: approved
- type: ValueObject
- fields:
  - name: string(255), e.g. `Checker`
  - paths+: string(255), from the root of the project
  - does: text(500), what it does, in about fifteen words
