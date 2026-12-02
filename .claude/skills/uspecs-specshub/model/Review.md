# Review

The review of items that no Scenario can test, such as an ArchitectureConstraint, a UIUXConstraint, the wording of a screen, or a compliance text. // TODO: its fields are a draft; it records the reviewer, the verdict, the date, and the version reviewed.

- extends: [VerificationCase](VerificationCase.md)

## Fields

| Field                      | Written | Meaning                               |
| -------------------------- | ------- | ------------------------------------- |
| `reviewer` (optional)      | bullet  | Who reviewed                          |
| `verdict: Verdict` (optional) | bullet  | `pass` or `fail`                      |
| `date` (optional)          | bullet  | When                                  |
| `version` (optional)       | bullet  | The version of the product reviewed   |
