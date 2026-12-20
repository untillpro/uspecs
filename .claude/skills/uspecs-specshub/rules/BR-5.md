# BR-5: Approved items are covered

```datalog
covered(X) :- link(X, V), type(V, "VerificationCase").
covered(X) :- progress(X, "verified"), not type(X, "VerificationCase").
in_journey(U) :- journey(U).
in_journey(X) :- journey(U), part_of(X, U), type(X, "Behavior").
needs_case(X) :- type(X, "ProductRequirement").
needs_case(X) :- type(X, "UCRequirement").
needs_case(X) :- type(X, "EntityGrant").
needs_case(X) :- type(X, "ChannelGrant"), field(X, "when").
todo("BR-5", X) :- needs_case(X), status(X, "approved"), not in_journey(X), not covered(X).
why("BR-5", X, "it is approved, and has no Scenario downstream, and is not `verified` yet", X) :- needs_case(X), status(X, "approved"), not in_journey(X), not covered(X).
bare_path(U, P) :- type(U, "UseCase"), status(U, "approved"), not journey(U), not covered(U), part_of(P, U), type(P, "Path"), not covered(P).
todo("BR-5", U) :- bare_path(U, P).
why("BR-5", U, "its path {} has no Scenario downstream yet", P) :- bare_path(U, P).
```

An item is approved first, and its Scenarios are written then, so one that is missing is still to do, and no error; a proposed item may have one, and a deferred or rejected one has none. An item that no Scenario tests is covered once it writes `progress: verified`, as someone checked it, and a use case so for all of its paths.

- checked_by: tool
- when: approving an item, or adding Scenarios
- violation: UC-12 approved, and no Scenario tagged `@UC-12-3a`
- fix: a Scenario tagged `@UC-12-3a`, which the tool lists as a `todo:` until then
