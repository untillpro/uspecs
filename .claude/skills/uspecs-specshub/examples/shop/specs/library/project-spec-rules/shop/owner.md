# Who owns a project

## Rules

### PJSR-1: The owner of a project is a team

A project outlives the people who work on it, so its owner is the team that answers for it, never a person.

- status: approved
- when: writing the owner of a project
- violation: `- owner: [library/Alex]`
- fix: `- owner: [library/OrderingTeam]`

### PJSR-2: A project that serves an API names its consumers in Exposes

The line of an API in `## Exposes` says which apps call it, so that a change of the API finds them.

- status: proposed
- when: adding an interface to `## Exposes`
- violation: `- Kitchen API, HTTP API, cmd/server/main.go: the tickets`
- fix: `- Kitchen API, HTTP API, cmd/server/main.go: the tickets, for the kitchen display`
