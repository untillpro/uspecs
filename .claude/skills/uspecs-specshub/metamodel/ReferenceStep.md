# ReferenceStep

A step that names another use case, which runs there as written. It is what Cockburn calls a sub use case. Its context, the home context of the use case it names, is what decides whether a use case is a Journey, see [UseCase-BR-4](UseCase.md#usecase-br-4-a-journey-reaches-several-contexts).

- extends: [Step](Step.md)

## Fields

| Field                        | Written | Meaning                                    |
| ---------------------------- | ------- | ------------------------------------------ |
| `upstreams`                  | never   | A ReferenceStep has no upstreams           |
| `use_case: UseCase`          | step    | The use case it names; never a Journey     |
| `actor: Actor` (derived)     | -       | The primary actor of the use case it names |
| `context: Context` (derived) | -       | The home context of the use case it names  |

## Rules

### ReferenceStep-BR-1: It names a use case by its name

A ReferenceStep is the link to the use case it names, then the name of that use case; it names a use case, never a Journey.

- checked_by: tool
- violation: `2. [UC-7] Pay`, where UC-7 is "Pay online"; `2. [UC-28] Order and pay at the kiosk`, a Journey
- fix: `2. [UC-7] Pay online`; the use cases of the Journey, one ReferenceStep each

### ReferenceStep-BR-2: It names a use case of the same context

In a use case with a home context, a ReferenceStep names only use cases of that same context.

- checked_by: tool
- violation: a ReferenceStep to UC-10 of `fulfilment` in UC-3 of `ordering`
- fix: a Journey that names UC-3 and UC-10

### ReferenceStep-BR-3: It has no upstreams, and no VerificationCase

```datalog
error("ReferenceStep-BR-3", S) :- reference_cites(S, U).
why("ReferenceStep-BR-3", S, "a ReferenceStep has no upstreams, and it names {}", U) :- reference_cites(S, U).
% Tracing lets a VerificationCase verify a step, and a ReferenceStep is the one step that none verifies
error("ReferenceStep-BR-3", V) :- type(V, "VerificationCase"), upstream(V, S), type(S, "ReferenceStep").
why("ReferenceStep-BR-3", V, "it verifies {}, a ReferenceStep, which no VerificationCase verifies; name a step of the use case that it names", S) :- type(V, "VerificationCase"), upstream(V, S), type(S, "ReferenceStep").
```

Nor has it a VerificationCase downstream, though Tracing lets one verify a step: its Normative items, its Knowledge, and its VerificationCases are those of the steps of the use case it names.

- checked_by: tool
- violation: `2. [UC-7] Pay online ([BR-3])`
- fix: `2. [UC-7] Pay online`, and BR-3 at the step of UC-7 that enforces it
