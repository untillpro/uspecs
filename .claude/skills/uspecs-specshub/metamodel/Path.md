# Path

A sequence of steps that ends in one outcome: the main success scenario, or an extension of it. The header of an extension, such as "2a. Payment is declined:", is its anchor and condition, not a step.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                                 | Written | Meaning                                                                                                                                                                                                                  |
| ------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `upstreams`                           | heading | The Normative items and the Knowledge that apply at it, in parentheses at the end of its heading                                                                                                                         |
| `status` (derived)                    | -       | The status of its use case                                                                                                                                                                                               |
| `anchor` (optional)                   | heading | Where an extension starts: a step, a range of steps, or any step; none for the main success scenario                                                                                                                     |
| `condition` (optional)                | heading | What happened at the anchor, e.g. "Payment is declined"; none for the main success scenario. In a Journey: a failure ending of the use case named at the anchor                                                          |
| `steps: Step+`                        | list    | ActionSteps or ReferenceSteps, see [Step](Step.md)                                                                                                                                                                       |
| `applies_in: Scope+` (optional)       | bullet  | For an extension, the variants where it runs, see [Variation](Variation.md); none means wherever its use case runs                                                                                                       |
| `applies_when: Condition+` (optional) | bullet  | For an extension, the settings where it runs, conditions on fields that all hold, see [SpecificationItem-BR-14](SpecificationItem.md#specificationitem-br-14-an-item-that-holds-only-under-a-setting-says-so-in-applies_when); none means whenever its use case runs |
| `ending: Ending`                      | bullet  | How the path ends: in success, in failure (Cockburn's "Fail!"), or back at a step of the main success scenario                                                                                                           |
| `back_to` (optional)                  | bullet  | The label of the step of the main success scenario where it continues, when its ending is `back`                                                                                                                         |

## Rules

### Path-BR-1: Its heading is `main`, or the label and the condition of an extension

Its heading is `main` for the main success scenario, or `<label>. <condition>` for an extension, with Cockburn's label: the step it is anchored at, then a letter, or `*` for an extension that can happen at any step; its upstreams follow in parentheses.

- checked_by: tool
- violation: `## Payment declined`
- fix: `## 3a. Payment is declined`

### Path-BR-2: An extension is anchored at a step that exists

An extension is anchored at a step that exists, or at any step.

- checked_by: tool
- violation: `## 7a. Payment is declined` in a use case with five steps
- fix: the label of the step where it happens, e.g. `## 3a.`

### Path-BR-3: It has at least one step, numbered from 1

A path has at least one step, numbered from 1.

- checked_by: tool
- violation: a path whose steps are numbered 1, 3, 4
- fix: 1, 2, 3

### Path-BR-4: It ends with `ending`, and `back` with `back_to`

A path ends with `- ending:`; the ending `back` needs `- back_to:`, the label of a step of the main success scenario, and only `back` has it.

- checked_by: tool
- violation: `- ending: back` without `back_to`; `- back_to: 2a1`
- fix: `- ending: back` and `- back_to: 2`

### Path-BR-5: A failure of a named use case is an extension at its ReferenceStep

A failure of a use case named by a ReferenceStep shows up as an extension anchored at that ReferenceStep, whose condition names the failure. A use case may leave such a failure unhandled; its path then ends with `fail` as well, and its minimal guarantee holds.

- checked_by: agent
- violation: an extension of a Journey for a failure of a payment, anchored at the step after the payment
- fix: anchor it at the ReferenceStep that names the payment

### Path-BR-6: A condition of several use cases is a requirement, not an extension in each

A condition that can happen at any step of several use cases, such as an outage or an idle timeout, is a requirement that applies at each of them, not a `*a` extension in each; `*a` is for what one use case handles in steps of its own.

- checked_by: agent
- violation: `## *a. The POS is offline` in five use cases
- fix: one ProductRequirement for an offline POS, which applies at the five use cases
