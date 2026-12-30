# TraceableItem

A SpecificationItem that takes part in links, e.g. a ProductRequirement or a Path.

- extends: [SpecificationItem](SpecificationItem.md)

## Fields

| Field                  | Written | Meaning                                                                                                                                                                                                                                                   |
| ---------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `upstreams: Upstream*` | bullet  | The TraceableItems upstream of it, see [Upstream](Upstream.md)                                                                                                                                                                                            |

## Prefixes

The prefix of the ID of a TraceableItem says its type:

- `UC`: a use case, a Journey included, e.g. `UC-12`
- `BR`: a BusinessRule, e.g. `BR-4`
- `R`: a ProductRequirement, e.g. `R-37`, `R-POS-1`
- `AR`: an AccessRule, e.g. `AR-1`
- `G`: a ProductGoal, e.g. `G-1`
- `NG`: a ProductNonGoal, e.g. `NG-2`
- `KB`: a Knowledge item, e.g. `KB-4`
- `SC`: a Scenario, e.g. `SC-7`

An item of these types is a [numbered item](../glossary.md#numbered-item): a new one takes its number from `uspecs.py reserve` of the checker, the next of its [series](../glossary.md#series), e.g. `R-POS` for R-POS-1, apart from `R`.

An Origin has its name as its ID, e.g. `ProductManagement`, `OnlineShoppers`, `GDPR`, and so has a [DesignItem](DesignItem.md), e.g. `Order`, linked by its qualified ID in backticks, e.g. `` [`TableQR/Bill`] ``. A part of a use case has the ID of the use case, `-`, and `main` for the main success scenario, e.g. `UC-12-main`; the label of an extension or of a step, which starts with a digit, or with `*` for an extension that can happen at any step, e.g. `UC-12-2a`, `UC-12-2a1`, `UC-12-*a`; or `R` and a number for a UCRequirement, e.g. `UC-12-R1`. The labels keep Cockburn's lowercase letters. A grant of an AccessRule has the ID of its rule, `-`, and a number, e.g. `AR-1-1`.

## Tracing

The links allowed: an arrow goes from the type of an upstream to the type of the item downstream, and its label is the type of the link. A subgraph is a group of types, e.g. Normative, and an arrow from or to it stands for an arrow from or to each type in it; a type outside every subgraph, Knowledge, is a group of its own. A rule takes out what an arrow allows too much, e.g. [ReferenceStep-BR-3](ReferenceStep.md#referencestep-br-3-it-has-no-upstreams-and-no-verificationcase).

```mermaid
graph TD
  subgraph Origin
    Stakeholder
    TargetGroup
    ExternalSpec
  end

  subgraph Goal
    ProductGoal
    ProductNonGoal
  end

  Knowledge

  subgraph Normative
    BusinessRule
    subgraph ProductNormative
      subgraph Requirement
        ProductRequirement
        UCRequirement
      end
      AccessRule
      EntityGrant
      ChannelGrant
    end
  end

  subgraph Behavior
    UseCase
    subgraph VerifiableBehavior
      Path
      subgraph Step
        ActionStep
        ReferenceStep
      end
    end
  end

  subgraph VerificationCase
    Scenario
  end

  subgraph DesignItem
    subgraph InteractionContext
      subgraph UIInteractionContext
        HTMLInteractionContext
      end
    end
    subgraph InteractionDesignComponent
      subgraph UIComponent
        HTMLComponent
      end
    end
  end

  Origin -->|sources| Goal
  Origin -->|sources| Knowledge
  Origin -->|sources| Normative
  Origin -->|sources| UseCase
  Origin -->|sources| DesignItem

  ProductGoal -->|refined by| ProductGoal
  ProductGoal -->|derives| Normative
  ProductGoal -->|derives| UseCase
  BusinessRule -->|derives| ProductNormative

  ProductRequirement -->|refined by| ProductRequirement
  ProductRequirement -->|refined by| UCRequirement

  ReferenceStep -->|references| UseCase
  ActionStep -->|supported by| InteractionContext

  Normative -->|applies at| Behavior
  Knowledge -->|applies at| Behavior
  Knowledge -->|applies at| Normative

  Normative -->|verified by| VerificationCase
  VerifiableBehavior -->|verified by| VerificationCase
```

Every link is written as an upstream of the item downstream, but two: "references", as the use case of a ReferenceStep, and "supported by", as `supports` of an [InteractionContext](InteractionContext.md).

```datalog
unwritten("references").
unwritten("supported by").
```

## Facts

What the checker gives from a specification to the rules in Datalog, see [Rules](README.md#rules):

- `type(X, T)`: X is an item of the specification, of the type T, of a type that extends T, or of a type in the group T of Tracing, e.g. `type("UC-7", "UseCase")`, `type("BR-3", "Normative")`
- `upstream(X, U)`: X names U as an upstream, as it is written: an ID, or a label in backticks, which names no TraceableItem
- `upstream_part(X, U)`: the upstream U of X has a `part`
- `reference_cites(S, U)`: the ReferenceStep S names U after its text, as an upstream
- `references(H, T)`: H references T: H names T as an upstream, H is a ReferenceStep and T its use case, or H links the LanguageItem T; a path and a step reference as their use case H
- `link(A, B)`: B is downstream of A by a link not written as an upstream: A is a ReferenceStep and B its use case; A is an ActionStep and B an InteractionContext that supports it; A is a default entity grant and B an ActionStep that requests what it enables, by an actor of it; or A is a ChannelGrant and B a use case that names its channel in `channels`
- `tracing(GA, GB, L)`: an arrow of the graph above, from GA to GB, of the label L
- `part_of(X, U)`: X is a path, a step, or a UCRequirement of the use case U
- `journey(U)`: the use case U is a Journey
- `grant_of(E, R)`: E is an entity grant of the AccessRule R
- `rule_of(X, E)`: X is a rule of the ModelElement E
- `status(X, S)`: S is the status of X, that of its use case for a path or a step, the tag of a Scenario
- `field(X, F)`: X has the field F written, e.g. `field("CG-2", "when")`
- `progress(X, P)`: X writes how far it is, P, `implemented` or `verified`: the flag of a Scenario, or the field `progress` of an item that no Scenario verifies
- `outside(S)`: the ActionStep S is outside the product, see [ActionStep-BR-5](ActionStep.md#actionstep-br-5-a-step-outside-the-product-is-not-verified)
- `product_level(S)`: the Scenario S is in a Feature at product level

What follows from them, for every rule:

```datalog
% A written link: an upstream that is a TraceableItem, of the type of an arrow of Tracing
link(A, B) :- upstream(B, A), type(A, "TraceableItem").
link_type(A, B, L) :- upstream(B, A), type(A, GA), type(B, GB), tracing(GA, GB, L), not unwritten(L).

% Linked at any distance
linked(A, B) :- link(A, B).
linked(A, C) :- link(A, B), linked(B, C).
```

An error of a rule is `error(<rule ID>, X)`, which the checker reports at X, and what is still to do and no error, `todo(<rule ID>, X)`, as [BR-5](../rules/BR-5.md); each `why(<rule ID>, X, <text>, Y)` says why, Y in place of `{}` in the text, and is reported at the line where X names Y as an upstream or references it, when it does.

## Rules

### TraceableItem-BR-1: An upstream is a TraceableItem

```datalog
error("TraceableItem-BR-1", X) :- upstream(X, U), not type(U, "TraceableItem").
why("TraceableItem-BR-1", X, "upstream {} names no TraceableItem, linked by its ID", U) :- upstream(X, U), not type(U, "TraceableItem").
```

- checked_by: tool
- violation: `- upstreams: [G-9]` where no G-9 exists; `- upstreams: [`Guest`]`
- fix: link an existing goal, requirement, or rule by its ID

### TraceableItem-BR-2: Links follow Tracing

```datalog
joined(A, B) :- link_type(A, B, L).
error("TraceableItem-BR-2", B) :- upstream(B, A), type(A, "TraceableItem"), not joined(A, B).
why("TraceableItem-BR-2", B, "no arrow of Tracing joins the type of its upstream {} to its type", A) :- upstream(B, A), type(A, "TraceableItem"), not joined(A, B).
```

- checked_by: tool
- violation: a ProductGoal as an upstream of an ActionStep
- fix: make the goal an upstream of the use case

### TraceableItem-BR-3: Its links form no cycle

```datalog
error("TraceableItem-BR-3", X) :- linked(X, X).
why("TraceableItem-BR-3", X, "its links lead back to it through {}", Y) :- link(X, Y), linked(Y, X).
```

- checked_by: tool
- violation: R-1 refined by R-2, and R-2 refined by R-1; G-1 refined by G-2, and G-2 refined by G-1
- fix: keep the link in one direction only

### TraceableItem-BR-4: Every item of ProductNormative reaches a goal

```datalog
% A use by a deferred or a rejected item counts only for an item as little decided
weak_use(X, Y) :- link(X, Y), status(Y, SY), more_decided("proposed", SY), status(X, SX), more_decided(SX, SY).
used_by(X, Y) :- link(X, Y), not type(Y, "VerificationCase"), not weak_use(X, Y).

reaches(X) :- type(G, "ProductGoal"), linked(G, X).
reaches(X) :- used_by(X, Y), reaches(Y).
reaches(X) :- link_type(P, X, "refined by"), reaches(P).
reaches(X) :- part_of(X, U), reaches(U).
reaches(X) :- grant_of(E, X), reaches(E).

no_goal(X) :- type(X, "ProductNormative"), not reaches(X).
error("TraceableItem-BR-4", X) :- no_goal(X).
why("TraceableItem-BR-4", X, "no goal is upstream of it, and nothing that reaches one uses it; name a goal as an upstream, or apply it at a use case that names one", X) :- no_goal(X), not used_by(X, _), not grant_of(_, X).
why("TraceableItem-BR-4", X, "its entity grant {} reaches no goal", E) :- no_goal(X), grant_of(E, X).
why("TraceableItem-BR-4", X, "it is used by {}, which reaches no goal", Y) :- no_goal(X), used_by(X, Y).
why("TraceableItem-BR-4", X, "it is used by {}, which is less decided and deferred or rejected", Y) :- no_goal(X), weak_use(X, Y).
```

A BusinessRule may name a goal, and need not, as it may state a fact of the business; an item derived from it reaches the goal that it names.

- checked_by: tool
- violation: R-UX-1 "Menu-first QR app", with `[PRD]` as its only upstream, and cited by no use case
- fix: a goal as its upstream, or a use case that it applies at

### TraceableItem-BR-5: It writes its progress only while it is approved and no Scenario verifies it

An item that no Scenario verifies writes how far it is itself, `- progress: implemented`, then `- progress: verified` in its place: a Normative item, a use case with no Scenario, for the whole of it, and a design item. `implemented` is written by whoever built it, an engineer or the agent, and `verified` by whoever saw it hold on the real product, or by the agent when they tell it to, never on its own. Who checked it, when, and how, by inspection, analysis, or demonstration, is in the commit that writes it; when it finds that the product does not do what the item says, the item stays `approved`, without its progress until the product does; when it finds a problem in the words of the item, that is settled at once, and the progress stays only if the product does what the item says then, or the item goes back to `proposed`, with its open question and without its progress ([SpecificationItem-BR-12](SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question)). A use case is no further than its UCRequirements, which write their own: it writes `implemented` once each of them is `implemented` or `verified`, and `verified` once each is `verified`, a deferred or a rejected one not counted.

```datalog
% A Scenario verifies it, or a part of it
tested(X, V) :- link(X, V), type(V, "Scenario").
tested(U, V) :- part_of(P, U), tested(P, V).
written(X) :- field(X, "progress"), not type(X, "VerificationCase").
% A UCRequirement that its use case waits for, to be written that far; a deferred or a rejected one is not counted
dropped(R) :- status(R, "deferred").
dropped(R) :- status(R, "rejected").
behind(U, R, "verified") :- type(U, "UseCase"), part_of(R, U), type(R, "UCRequirement"), not dropped(R), not progress(R, "verified").
behind(U, R, "implemented") :- type(U, "UseCase"), part_of(R, U), type(R, "UCRequirement"), not dropped(R), not progress(R, "implemented"), not progress(R, "verified").

error("TraceableItem-BR-5", X) :- written(X), tested(X, _).
error("TraceableItem-BR-5", X) :- written(X), not status(X, "approved").
error("TraceableItem-BR-5", X) :- written(X), journey(X).
error("TraceableItem-BR-5", X) :- written(X), progress(X, "partly").
error("TraceableItem-BR-5", U) :- written(U), progress(U, P), behind(U, _, P).
why("TraceableItem-BR-5", X, "{} verifies it, so its progress follows from its Scenarios, and is not written", V) :- written(X), tested(X, V).
why("TraceableItem-BR-5", X, "its progress is written, and it is not approved", X) :- written(X), not status(X, "approved").
why("TraceableItem-BR-5", X, "it is a Journey, whose progress follows from the use cases that its steps name", X) :- written(X), journey(X).
why("TraceableItem-BR-5", X, "`partly` is never written: its progress is `implemented` or `verified`", X) :- written(X), progress(X, "partly").
why("TraceableItem-BR-5", U, "its requirement {} is not verified yet", R) :- written(U), progress(U, "verified"), behind(U, R, "verified").
why("TraceableItem-BR-5", U, "its requirement {} is not implemented yet", R) :- written(U), progress(U, "implemented"), behind(U, R, "implemented").
```

- checked_by: tool, partly
- violation: `- progress: verified` of UC-12, which SC-7 verifies; of R-9, still proposed; of UC-14, whose UC-14-R1 writes none; written by the agent, as the code builds
- fix: no `progress` in UC-12; R-9 approved first; UC-14-R1 checked and written `verified` first; `implemented`, and `verified` by whoever checks it on the product
