# Review

The review of items that no Scenario can test, such as a requirement on the architecture or on the UI and UX, the wording of a screen, or a compliance text, by one of the three methods of verification that are not a test, after ISO 29148 and Wiegers: inspection, analysis, or demonstration. Whichever its method, it records the reviewer, the verdict, the date, and the version reviewed.

- extends: [VerificationCase](VerificationCase.md)

## Fields

| Field                         | Written | Meaning                                                                                                                                                                                                                                                                                       |
| ----------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `method: VerificationMethod`  | bullet  | How it verifies: `inspection`, someone examines the item, e.g. the code, a screen, or a text, and accepts it; `analysis`, someone reasons or models, e.g. a load estimate or a threat analysis, and records it; `demonstration`, someone operates the product and observes it, with no measurement |
| `reviewer` (optional)         | bullet  | Who reviewed                                                                                                                                                                                                                                                                                  |
| `verdict: Verdict` (optional) | bullet  | `pass` or `fail`                                                                                                                                                                                                                                                                              |
| `date` (optional)             | bullet  | When                                                                                                                                                                                                                                                                                          |
| `version` (optional)          | bullet  | The version of the product reviewed                                                                                                                                                                                                                                                           |
