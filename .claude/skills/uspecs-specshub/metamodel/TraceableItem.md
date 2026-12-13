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
- `RV`: a Review, e.g. `RV-3`

An item of these types is a [numbered item](../glossary.md#numbered-item): a new one takes its number from `uspecs.py reserve` of the checker, the next of its [series](../glossary.md#series), e.g. `R-POS` for R-POS-1, apart from `R`.

An Origin has its name as its ID, e.g. `ProductManagement`, `GDPR`, and so has a [DesignItem](DesignItem.md), e.g. `Order`, linked by its qualified ID in backticks, e.g. `` [`TableQR/Bill`] ``. A part of a use case has the ID of the use case, `-`, and `main` for the main success scenario, e.g. `UC-12-main`; the label of an extension or of a step, which starts with a digit, or with `*` for an extension that can happen at any step, e.g. `UC-12-2a`, `UC-12-2a1`, `UC-12-*a`; or `R` and a number for a UCRequirement, e.g. `UC-12-R1`. The labels keep Cockburn's lowercase letters. A grant of an AccessRule has the ID of its rule, `-`, and a number, e.g. `AR-1-1`.

## Rules

### TraceableItem-BR-1: An upstream is a TraceableItem

Every upstream names an existing TraceableItem, linked by its ID.

- checked_by: tool
- violation: `- upstreams: [G-9]` where no G-9 exists; `- upstreams: [`Guest`]`
- fix: link an existing goal, requirement, or rule by its ID

### TraceableItem-BR-2: Links follow Tracing

The type of each upstream of an item is joined to the type of the item by an arrow of Tracing, the graph below, whose label is the type of the link. A subgraph is a group of types, e.g. Normative, and an arrow from or to it stands for an arrow from or to each type in it; a type outside every subgraph, Knowledge, is a group of its own; a use case is `UC`. Only two links are not written as upstreams: "references", as the use case of a ReferenceStep, and "supported by", as `supports` of an [InteractionContext](InteractionContext.md).

```mermaid
graph TD
  subgraph Origin
    Stakeholder
    ExternalSpec
  end

  subgraph Goal
    ProductGoal
    ProductNonGoal
  end

  Knowledge

  subgraph Normative
    BusinessRule
    subgraph Requirement
      ProductRequirement
      UCRequirement
    end
    AccessRule
    EntityGrant
    ChannelGrant
  end

  subgraph Behavior
    UC
    Path
    subgraph Step
      ActionStep
      ReferenceStep
    end
  end

  subgraph VerificationCase
    Scenario
    Review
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

  Origin -->|sources| ProductGoal
  Origin -->|sources| ProductNonGoal
  Origin -->|sources| Knowledge
  Origin -->|sources| BusinessRule
  Origin -->|sources| Requirement
  Origin -->|sources| AccessRule
  Origin -->|sources| ChannelGrant
  Origin -->|requests| UC
  Origin -->|sources| DesignItem

  ProductGoal -->|derives| ProductRequirement
  ProductGoal -->|derives| UC
  BusinessRule -->|derives| Requirement

  ProductRequirement -->|refined by| ProductRequirement
  ProductRequirement -->|refined by| UCRequirement

  ReferenceStep -->|references| UC
  ActionStep -->|supported by| InteractionContext

  Normative -->|applies at| UC
  Normative -->|applies at| Path
  Normative -->|applies at| ActionStep
  Knowledge -->|applies at| UC
  Knowledge -->|applies at| Path
  Knowledge -->|applies at| ActionStep
  Knowledge -->|applies at| Requirement

  Requirement -->|verified by| VerificationCase
  EntityGrant -->|verified by| VerificationCase
  ChannelGrant -->|verified by| VerificationCase
  Path -->|verified by| VerificationCase
  ActionStep -->|verified by| Scenario
```

- checked_by: tool
- violation: a ProductGoal as an upstream of an ActionStep
- fix: make the goal an upstream of the use case

### TraceableItem-BR-3: No cycle

Links form no cycle.

- checked_by: tool
- violation: R-1 refined by R-2, and R-2 refined by R-1
- fix: keep the link in one direction only
