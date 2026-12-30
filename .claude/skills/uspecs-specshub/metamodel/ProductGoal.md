# ProductGoal

An outcome or an impact that the product commits to, e.g. "Guests order and pay without waiting for staff", see [Goal](../glossary.md#goal). It is a statement, sourced by an Origin, who wants it once that is known, see [Goal origin](../glossary.md#goal-origin), and derives the use cases and the Normative items that serve it, see [Tracing](TraceableItem.md#tracing): a use case names one, or a requirement that has one upstream of it, an item of [ProductNormative](ProductNormative.md) reaches one, and a BusinessRule may name one. It may be refined by narrower goals, its sub-goals, each of which names it as an upstream, see [Refinement](../glossary.md#refinement). How to write one: [Goals](../guides/goals.md).

- extends: [Goal](Goal.md)

## Fields

| Field                          | Written | Meaning                                                                                                                                                                                                                                             |
| ------------------------------ | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `progress: Progress` (derived) | -       | From its sub-goals, and the use cases that name it, or a ProductRequirement that has it upstream, at any distance, each counted once; the Journeys, and the use cases and the sub-goals that are deferred or rejected, not counted, nor a sub-goal under which nothing is counted: `implemented` when each is `implemented` or `verified`, `verified` when each is `verified`, and `partly` when one is, or is `partly` |

## Rules

### ProductGoal-BR-1: It says what changes for people or for the business

A ProductGoal names an [outcome or an impact](../glossary.md#output-outcome-and-impact), never an output. The test: does it say what changes for people or for the business, or what the product does or has? The second is a requirement, and what it is for is the goal.

- checked_by: agent
- violation: "Guest checkout", "A shopper buys without an account"
- fix: "More shoppers finish their purchase", and the checkout a ProductRequirement that names it

### ProductGoal-BR-2: It can be measured

A ProductGoal is worded so that one can tell whether it is reached: for an outcome from what people do or feel, for an impact from the results of the organization. Its text gives a measure, e.g. "in under 10 minutes" or "measured by the time to a first order", only when whoever wants the goal has one, or agreed to it; one is never invented.

- checked_by: agent
- violation: "A best-in-class checkout"
- fix: "More shoppers finish their purchase", as one can count the purchases finished; the text needs no measure

### ProductGoal-BR-3: It says "the product", and names no part of it and no solution

A ProductGoal says "the product", never a part of it, such as an app or a screen, nor how it is reached; a requirement names the part and the solution. Its name may be a quality, e.g. "Learnable", when its text says what people gain.

- checked_by: agent
- violation: "The cashier screen of the POS app is laid out like the till that the staff know"
- fix: "New staff soon take orders with no help", and the layout a ProductRequirement that names it

### ProductGoal-BR-4: What refines it is narrower, and never an impact under an outcome

A sub-goal is a means to the goal it refines: an impact is refined by a narrower impact or by an outcome, and an outcome by a narrower outcome. Refinement is allowed, never required.

- checked_by: agent
- violation: "More revenue from the online shop", which names "More shoppers finish their purchase" as its upstream
- fix: the reverse, the purchases finished refine the revenue
