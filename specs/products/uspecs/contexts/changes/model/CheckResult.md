# CheckResult: Check result

What came of a check that a tool makes, e.g. the checker or the tests of a project, with who says so.

- status: approved
- type: ValueObject
- fields:
  - result: one of `Open`, `Passed`, `Failed`, `Accepted`: `Open` until the tool has run, and `Accepted` when a person takes it as it is, whatever the tool says
  - summary?: string(255), what the tool found, e.g. "11 passed"
  - fingerprint?: string(20), a short code computed from the paths and the content of the files that were checked, e.g. `3f9c2ab1`; always there when it is `Passed` or `Failed`
  - accepted_by?: string(255), the person who accepted it, always there when it is `Accepted`
  - reason?: text(1000), why they accepted it, e.g. "the test server is down"

## Rules

### CheckResult-BR-1: Only the tool, or a person, sets it

`Passed` and `Failed` are written by the tool alone, when it has run; `Accepted` is of a person, and a coding agent writes it only when that person tells it to. A coding agent never sets a result on its own, also when it has seen the tool pass.

- status: approved

### CheckResult-BR-2: It holds for the files that were checked

A result with no fingerprint is `Open`, unless it is `Accepted`. One whose fingerprint is not that of the files as they are now is `Open` again, as long as its part is not committed, that of the plan always, and that of the hub until it is merged, or, with no pull request of it, until it is cleaned up; what changes a part once it is committed is covered by the checks that come after.

- status: approved
