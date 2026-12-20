# UCRequirement

A requirement of one use case, written under `## Requirements` of its file, e.g. `UC-12-R1`. It applies at the use case, a path, or an action step.

- extends: [Requirement](Requirement.md)

## Rules

### UCRequirement-BR-1: It applies only within its use case

```datalog
within_use_case(X, U) :- part_of(X, U).
within_use_case(U, U) :- type(U, "UseCase").
outside_use_case(X, R) :- upstream(X, R), type(R, "UCRequirement"), type(X, "Behavior"), part_of(R, U), not within_use_case(X, U).
error("UCRequirement-BR-1", X) :- outside_use_case(X, R).
why("UCRequirement-BR-1", X, "{} applies only within its own use case", R) :- outside_use_case(X, R).
```

One that a second use case needs becomes a ProductRequirement, and keeps its ID.

- checked_by: tool
- violation: a step of UC-7 with `([UC-12-R1])`
- fix: move UC-12-R1 to `normative/` as a ProductRequirement, keeping its ID

### UCRequirement-BR-2: It adds what the steps do not say

A UCRequirement adds what the steps do not say, and never repeats a step.

- checked_by: agent
- violation: "The guest can pay by card" next to the step "TableGuest pays by card"
- fix: delete the UCRequirement; the step states it

### UCRequirement-BR-3: It is no more decided than its use case

```datalog
error("UCRequirement-BR-3", R) :- type(R, "UCRequirement"), part_of(R, U), status(R, SR), status(U, SU), more_decided(SR, SU).
why("UCRequirement-BR-3", R, "it is more decided than its use case {}", U) :- type(R, "UCRequirement"), part_of(R, U), status(R, SR), status(U, SU), more_decided(SR, SU).
error("UCRequirement-BR-3", R) :- type(R, "UCRequirement"), part_of(R, U), status(U, "approved"), status(R, "proposed").
why("UCRequirement-BR-3", R, "its use case {} is approved, and it is proposed; approve, defer, or reject it", U) :- type(R, "UCRequirement"), part_of(R, U), status(U, "approved"), status(R, "proposed").
```

A use case is approved once each of its UCRequirements is decided: approved, deferred, or rejected.

- checked_by: tool
- violation: UC-26 deferred, and UC-26-R1 proposed
- fix: `- status: deferred` in UC-26-R1
