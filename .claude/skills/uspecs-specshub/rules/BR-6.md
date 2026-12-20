# BR-6: A Journey is not verified

```datalog
error("BR-6", X) :- in_journey(X), covered(X).
why("BR-6", X, "{} verifies a Journey, whose use cases are verified in its place", V) :- in_journey(X), link(X, V), type(V, "VerificationCase").
```

- checked_by: tool
- when: adding Scenarios
- violation: a Scenario tagged `@UC-28-main`, where UC-28 is a Journey
- fix: Scenarios of the use cases that UC-28 names
