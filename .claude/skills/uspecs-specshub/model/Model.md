# Model

A grouping of the ModelElements that two or more contexts use alike, by topic, e.g. `Money`. It is at product level only, in `model/` at the root, as the rules that several contexts share are in `normative/`; it can hold other Models, its topics, see [BR-25](../rules/BR-25.md), and it is neither a SpecificationItem nor traced. It plays the part of the Shared Kernel of Domain-Driven Design, shared by all the contexts at once, with no list of who shares it.

Where an element goes: a term that one context would change alone belongs to that context, which the others read; a type that several contexts use alike, and whose meaning none of them defines, goes here, see [Model-BR-5](#model-br-5-what-no-context-defines). Start with every such element in `model/` itself, and split off a topic only when the person asks.

## Fields

| Field                     | Written | Meaning                                                  |
| ------------------------- | ------- | -------------------------------------------------------- |
| `elements: ModelElement*` | folder  | The elements of the topic, see [ModelElement](ModelElement.md) |
| `model: Model*`           | folder  | The topics below it                                      |

The elements follow the rules of the skill that the elements of a context follow; the rules below come on top, as they belong to no context. A context links an element of the product as any element, e.g. `` - price: [`Money`] ``, and depends on no other context for it: an element of the product needs no exposing ([Context-BR-8](Context.md#context-br-8-only-what-another-context-exposes)), and the context map of the overview draws no arrow for it.

## Rules

### Model-BR-1: No Entity

Its elements are value objects, simple types, and enums: an Entity is changed by use cases, and a use case changes only its home context ([ActionStep-BR-4](ActionStep.md#actionstep-br-4-a-change-in-its-home-context-only)).

- checked_by: tool
- violation: `Tenant`, an entity, in `model/`
- fix: `Tenant` in the context whose use cases change it, e.g. `venue`, which the others read

### Model-BR-2: It depends on no context

Its elements link no context, and nothing of a context: they may link one another, and items at product level, such as an Actor or a BusinessRule.

- checked_by: tool
- violation: `Money` with "A [`Location`] sells in one currency"
- fix: the sentence in `Location` of `venue`, which uses `Money`

### Model-BR-3: Two contexts at least

Each of its elements is linked by two or more contexts, directly or through the elements of the product that link it; an element that one context alone links belongs in that context.

- checked_by: tool
- violation: `PickupTime` in `model/`, linked by `fulfilment` alone
- fix: `PickupTime` in `fulfilment`

### Model-BR-4: An ID of its own

No context has an element with the ID of an element of the product, which is in the language of every context.

- checked_by: tool
- violation: `Money` in `model/`, and a `Money` in `contexts/payment/model/`
- fix: one `Money`, in `model/`; or the element of `payment` named for what it is, e.g. `Tip`

### Model-BR-5: What no context defines

A type that several contexts use alike, and whose meaning none of them defines, goes in `model/`; a type whose meaning one context defines stays in it, and the others read it. The overview draws the candidates in the graph of the Conformist value types of its context map: the value types that a context exposes, and other contexts adopt.

- checked_by: agent
- violation: `Money` in `payment`, used alike by `catalog`, `ordering`, and `venue`
- fix: `Money` in `model/`
