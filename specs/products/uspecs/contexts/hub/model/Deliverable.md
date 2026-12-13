# Deliverable

What is delivered and runs, or is installed, such as a desktop app or a server, a file of the deliverables of the hub, built from its projects.

- status: approved
- type: Entity
- identity: its ID, the name of its file, within its hub
- owner: [`Hub`]
- fields:
  - id: string(255), e.g. `uspecsui`
  - description: text(1000)
  - kind: string(40), e.g. `desktop app`
  - built_from*: [`Project`]
  - built_by?: [`Project`], the project that builds and releases it, e.g. its DevOps project

[`Hub`]: Hub.md
[`Project`]: Project.md
