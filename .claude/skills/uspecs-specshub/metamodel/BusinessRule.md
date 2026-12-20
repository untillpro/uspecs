# BusinessRule

A rule of the business that the product enforces, e.g. "A bill is paid only once". It is Normative: it is sourced by an Origin, derives the items of [ProductNormative](ProductNormative.md) that enforce it, a Requirement, an AccessRule, or a grant, and applies at the behaviours that enforce it. It may name the ProductGoal that it is there for, e.g. "A guest pays before the kitchen starts" for "No unpaid orders", and need not, as "VAT is 21%" names none; and a VerificationCase may verify it, e.g. a Scenario with the rows of its decision table as its examples, where it is tested otherwise at the behaviours that enforce it. Its links are those of a Requirement, and what it says tells the two apart: a rule would still hold if the business ran without this product, as "A bill is paid only once" holds with a paper till, and a requirement, a "shall" on the product, would not. Most rules are at product level; a rule about one ModelElement alone, such as what a valid value of it is, is a rule of that element, in its file. The overview lists the rules at product level only: the rules of an element are details of the model, as its fields are.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                                                            |
| ------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `applies_in: Scope+` (optional)       | bullet  | The variants where it holds, see [Variation](Variation.md); none means everywhere                                                                                                                  |
| `applies_when: Condition+` (optional) | bullet  | The settings where it holds, conditions on fields that all hold, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when); none means whatever the settings |
| `progress: Progress` (optional)       | bullet  | How far it is, written by hand while no Scenario verifies it: `implemented`, once it is built, then `verified` in its place, once someone saw it hold on the real product; none before, see [TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it) |
| `element: ModelElement` (derived)     | -       | For a rule of an element, the ModelElement whose file holds it; `none` in `normative/`                                                                                                             |

## Rules

### BusinessRule-BR-1: A rule about one element alone is in its file, any other at product level

A BusinessRule is defined at product level, in `normative/`, with an ID `BR-n`. A rule about one ModelElement alone, such as what a valid value of it is, is defined in the file of that element, under `## Rules`, as a `###` item with the ID `<Element>-BR-n`, e.g. `Money-BR-1`, numbered from 1 in the element. A rule is placed by what it is about, never by where it applies, unlike a requirement ([Requirement-BR-1](Requirement.md#requirement-br-1-a-requirement-of-one-use-case-alone-belongs-to-it)): a rule that one use case enforces is in `normative/` too, so that it keeps its ID when another use case enforces it. Use cases refer to both by ID.

- checked_by: agent
- violation: a use case that states "a bill is paid only once" in a step, with no BusinessRule
- fix: a BusinessRule in `normative/`, named in parentheses at the end of the step

### BusinessRule-BR-2: It applies at a behavior directly or through an item that it derives, never both

A BusinessRule applies at a Behavior directly when the text of that Behavior fully states the enforcement, which only reading tells; otherwise it goes through an item that it derives, a Requirement, an AccessRule, or a grant, never both at one Behavior.

```datalog
% A rule applies at a behavior directly, and also through an item that it derives
both_ways(R, N, B) :- type(R, "BusinessRule"), type(B, "Behavior"), link(R, B), link(R, N), link(N, B).

error("BusinessRule-BR-2", B) :- both_ways(_, _, B).
why("BusinessRule-BR-2", B, "rule {} applies at it directly, and also through an item that the rule derives; keep one of the two ways", R) :- both_ways(R, _, B).
```

- checked_by: tool, partly
- violation: BR-3 applies at a step, and also derives a requirement that applies at the same step
- fix: keep one of the two ways

### BusinessRule-BR-3: A rule of an element is about it alone

A rule of an element says what a valid value or state of it is, and links no LanguageItem but its element and the elements its fields hold; a rule that names another element, or says who does what or when, is a BusinessRule in `normative/`.

- checked_by: tool, partly
- violation: `Money-BR-2` with "A [`Location`] sells in one currency"; `Bill-BR-2` with "The guest pays the bill before leaving"
- fix: the first in `Location`, the second a BusinessRule in `normative/`

### BusinessRule-BR-4: A decision table that computes a field gives it in its column `→`

A rule that a field is `computed by`, and that is a decision table, gives that field in its column `→`, e.g. `` → `status` of the [`Bill`] ``, each cell of it a value of the field; a column of a condition is headed by a field of an element, after the fields of its path, e.g. `` `lines.payment` of the [`Bill`] ``, each cell `-`, values in backticks joined by `or`, `not` before them for any other value, or, over a collection, `all`, `any`, or `none` before them. Rows that overlap give the same outcome, unless the bullet "The first row that matches gives the outcome" under the table reads it by its first row. When each condition holds values that can be listed, every case of them matches a row; where none does, a field that only its rule gives has no value, an error, and a lifecycle that steps also move stays as it is, which the tool lists for the author to confirm.

- checked_by: tool
- violation: the rule of `status` of `Bill` with the rows `all `Paid`` and `none `Paid` or `PartlyPaid``, which no row of lines `Paid` and `Unpaid` matches; the same rows and a row `any `Paid` or `PartlyPaid``, with no bullet under them, where lines all `Paid` match the first and the last, which give different outcomes
- fix: a row for the case, e.g. `-` last, which gives `PartlyPaid`, as the source says; the bullet "The first row that matches gives the outcome"
