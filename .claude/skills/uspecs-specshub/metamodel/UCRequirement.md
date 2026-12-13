# UCRequirement

A requirement of one use case, written under `## Requirements` of its file, e.g. `UC-12-R1`. It applies at the use case, a path, or an action step.

- extends: [Requirement](Requirement.md)

## Rules

### UCRequirement-BR-1: Only within its use case

A UCRequirement applies only at its own use case, its paths, or its action steps. One that a second use case needs becomes a ProductRequirement, and keeps its ID.

- checked_by: tool
- violation: a step of UC-7 with `([UC-12-R1])`
- fix: move UC-12-R1 to `normative/` as a ProductRequirement, keeping its ID

### UCRequirement-BR-2: What the steps do not say

A UCRequirement adds what the steps do not say, and never repeats a step.

- checked_by: agent
- violation: "The guest can pay by card" next to the step "TableGuest pays by card"
- fix: delete the UCRequirement; the step states it

### UCRequirement-BR-3: Deferred with its use case

A UCRequirement of a deferred use case is deferred too.

- checked_by: tool
- violation: UC-26 deferred, and UC-26-R1 proposed
- fix: `- status: deferred` in UC-26-R1
