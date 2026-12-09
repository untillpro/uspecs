# BusinessRule

A rule of the business that the product enforces, e.g. "A bill is paid only once". It is Normative: it is sourced by an Origin, derives Requirements, and applies at the behaviours that enforce it. Most rules are at product level; a rule about one ModelElement alone, such as what a valid value of it is, is a rule of that element, in its file. The overview lists the rules at product level only: the rules of an element are details of the model, as its fields are.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                                                            |
| ------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional)       | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere                                                                                                                  |
| `applies_when: Condition+` (optional) | bullet  | The settings where it holds, conditions on fields that all hold, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-scoped-by-a-setting); none means whatever the settings |
| `element: ModelElement` (derived)     | -       | For a rule of an element, the ModelElement whose file holds it; `none` in `normative/`                                                                                                             |

## Rules

### BusinessRule-BR-1: At product level, or in its element

A BusinessRule is defined at product level, in `normative/`, with an ID `BR-n`. A rule about one ModelElement alone, such as what a valid value of it is, is defined in the file of that element, under `## Rules`, as a `###` item with the ID `<Element>-BR-n`, e.g. `Money-BR-1`, numbered from 1 in the element. A rule is placed by what it is about, never by where it applies, unlike a requirement ([Requirement-BR-1](Requirement.md#requirement-br-1-where-a-requirement-goes)): a rule that one use case enforces is in `normative/` too, so that it keeps its ID when another use case enforces it. Use cases refer to both by ID.

- checked_by: agent
- violation: a use case that states "a bill is paid only once" in a step, with no BusinessRule
- fix: a BusinessRule in `normative/`, named in parentheses at the end of the step

### BusinessRule-BR-2: Directly or through a requirement

A BusinessRule applies at a Behavior directly when the text of that Behavior fully states the enforcement; otherwise it goes through a Requirement, never both.

- checked_by: agent
- violation: BR-3 applies at a step, and also derives a requirement that applies at the same step
- fix: keep one of the two ways

### BusinessRule-BR-3: A rule of an element is about it alone

A rule of an element says what a valid value or state of it is, and links no LanguageItem but its element and the elements its fields hold; a rule that names another element, or says who does what or when, is a BusinessRule in `normative/`.

- checked_by: tool, partly
- violation: `Money-BR-2` with "A [`Location`] sells in one currency"; `Bill-BR-2` with "The guest pays the bill before leaving"
- fix: the first in `Location`, the second a BusinessRule in `normative/`

### BusinessRule-BR-4: A decision table that computes a field

A rule that a field is `computed by`, and that is a decision table, gives that field in its column `→`, e.g. `` → `status` of the [`Bill`] ``, each cell of it a value of the field; a column of a condition is headed by a field of an element, after the fields of its path, e.g. `` `lines.payment` of the [`Bill`] ``, each cell `-`, values in backticks joined by `or`, `not` before them for any other value, or, over a collection, `all`, `any`, or `none` before them. Rows that overlap give the same outcome, unless the bullet "The first row that matches gives the outcome" under the table reads it by its first row. When each condition holds values that can be listed, every case of them matches a row; where none does, a field that only its rule gives has no value, an error, and a lifecycle that steps also move stays as it is, which the tool lists for the author to confirm.

- checked_by: tool
- violation: the rule of `status` of `Bill` with the rows `all `Paid`` and `none `Paid` or `PartlyPaid``, which no row of lines `Paid` and `Unpaid` matches; the same rows and a row `any `Paid` or `PartlyPaid``, with no bullet under them, where lines all `Paid` match the first and the last, which give different outcomes
- fix: a row for the case, e.g. `-` last, which gives `PartlyPaid`, as the source says; the bullet "The first row that matches gives the outcome"
