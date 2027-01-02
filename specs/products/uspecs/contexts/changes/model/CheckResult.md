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

### CheckResult-BR-3: How its fingerprint is computed

Its fingerprint is the first 8 characters, in lower case, of the SHA-256 of the files that were checked, so that every program, on every computer, computes the same.

- status: approved

How the files are read:

- The files are sorted by their paths, byte by byte in UTF-8, and each counts as its path, a zero byte, its content, and a zero byte; those that git ignores are left out
- A path starts with the name of the hub in its `hub.yml`, or that of the repository in `repos.yml`, never with that of a folder, which differs in a worktree; then it goes from the root, with `/` on Windows too, e.g. `shop/specs/products/shop/_index.md`; that of a plan and of its lists is the name of the file alone
- Each CRLF is read as LF, as git writes the one or the other by the computer
- The files are those of its part: of the plan itself, the plan and its lists of checks, without what is written into them as the work goes on: the marks, `round`, `result`, `pull_request_url`, the findings of the reviews, and the questions; of the specifications, all those that the change has updated since its branch left the default branch, new files too; of a code, those in the scope of its project, and those that the plan names; of the hub, all of these but the plan

It is no signature, as whoever wants to can compute it too; so the last check of a plan runs everything again, [Plan-BR-2].

[Plan-BR-2]: Plan.md#plan-br-2-its-last-check-trusts-no-result
