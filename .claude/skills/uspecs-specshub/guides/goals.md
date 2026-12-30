# Goals

How to write or review the goals of a product. The terms are in the glossary, section [Goals](../glossary.md#goals), and the rules in [ProductGoal](../metamodel/ProductGoal.md).

## Steps

1. Ask who wants the product, and what changes for them: the [target group](../glossary.md#target-group), the business, engineering, an authority; that is its [goal origin](../glossary.md#goal-origin), which the goal names once it is known, and which is never guessed
2. Draft an outline: the goals, their sub-goals, and the requirements that they derive, a line each
3. Decide the outline with the person, goal by goal; write no file before that; with no person to decide, stop at the outline, and record what is undecided as [open questions](open-questions.md)
4. Write the goals, then the requirements, then the upstreams of what names them; an item that refines several names its main parent first ([Refinement](../glossary.md#refinement))

## A good goal

- It says what changes for people or for the business, not what the product does or has ([ProductGoal-BR-1](../metamodel/ProductGoal.md#productgoal-br-1-it-says-what-changes-for-people-or-for-the-business))
  - Goal: "More shoppers finish their purchase"
  - Requirement: "A shopper buys without an account"
- To find the goal of a requirement, ask what it is for: "so that more shoppers finish their purchase"
- It says "the product", and names no part of it and no solution ([ProductGoal-BR-3](../metamodel/ProductGoal.md#productgoal-br-3-it-says-the-product-and-names-no-part-of-it-and-no-solution))
- Its name may be a quality, e.g. Learnable; its text says what people gain from it
- It can be measured, as one can tell whether it is reached; its text gives a measure only when whoever wants it has one, so ask, or agreed to it, never one invented ([ProductGoal-BR-2](../metamodel/ProductGoal.md#productgoal-br-2-it-can-be-measured))
- A quality has its standard name and meaning, e.g. of ISO/IEC 25010: learnable, operable

## The real reason

- Ask why a requirement is there, never guess; the reason may be the business, e.g. a small budget
- No goal is written only so that an item reaches one: that is an open question
- When a link is not obvious, or an item serves two goals, its `description` says why ([Upstream](../metamodel/Upstream.md))

## Not a goal, nor a non-goal

- What the product cannot do yet, unless someone decided it
- A guess about people or the world: [Knowledge](../metamodel/Knowledge.md), `proposed`

## Changing goals

- A goal reworded keeps its ID; the ID of one removed is given to no other
- A feature among the goals becomes a requirement, under the goal that it serves
