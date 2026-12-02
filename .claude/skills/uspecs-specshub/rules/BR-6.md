# BR-6: A Journey is not verified

A Journey has no VerificationCase downstream; the use cases it names are verified.

- checked_by: tool
- when: adding Scenarios and Reviews
- violation: a Scenario tagged `@UC-28-main`, where UC-28 is a Journey
- fix: Scenarios of the use cases that UC-28 names
