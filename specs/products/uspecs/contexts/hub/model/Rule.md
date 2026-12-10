# Rule

A rule of a rule set, a heading of the file of its topic: its ID, a series per rule set, its statement, and when it applies, how it is broken, and how it is fixed.

- status: approved
- type: ValueObject
- fields:
  - id: string(20), e.g. `CR-2`, unique within its rule set, which its key prefixes, e.g. `python/CR-2`
  - statement: string(255)
  - status: one of `Proposed`, `Approved`, `Deferred`, `Rejected`
  - when: text(1000)
  - violation: text(1000)
  - fix: text(1000)
