# Industry

Summaries of the published sources that [elements.md](../elements/README.md) and [rules.md](../rules.md) compare the MetaModel with: what each source defines, and how it structures a specification.

Start with the [Glossary](glossary.md): how the sources define five terms, use case, requirement, goal, constraint, and business rule, with the nuances that cut across them, and the terms of the design. [Goals, outcomes, and non-goals](goals-outcomes-2026.md) quotes those who define what the section Goals of the glossary of the skill does.

The sources, the most valuable to SpecsHub first. The order is the judgement of the authors of the skill, of what SpecsHub takes from each, not a ranking of the sources themselves:

1. [Cockburn, Writing Effective Use Cases](cockburn-use-cases-2000.md), 2001, read in its pre-publication draft of 2000: a use case as a contract for the behaviour of a system, written as prose, as much as is needed; behind the use cases, paths, steps, and extensions of SpecsHub
2. [Wiegers and Beatty, Software Requirements](wiegers-requirements-2013.md), third edition, 2013: the few practices for requirements that prevent most failures of projects; behind its requirements and business rules, and close to its `// TODO` marks, his TBDs
3. [SysML](sysml-concepts-2025.md), v1.7 of 2024 and v2.0 of 2025: the modeling language of the OMG for systems engineering; behind its links between items, and its verification
4. [Adzic, Specification by Example](adzic-spec-by-example-2011.md), 2011: requirements turned into executable tests, from a goal to examples, and from examples to a specification; behind its Scenarios
5. [Larman, Applying UML and Patterns](larman-uml-patterns-2004.md), second edition, 2001, read; the third, of 2004, is the current one: object-oriented analysis and design, taught along one case study, a point-of-sale system
6. [RUP, the Rational Unified Process](rup-process-2006.md), edition of 2001, unchanged on these points in 7.0.1 of 2006: a process sold as a product, guidance on who does what, when, and with which document
7. [arc42](arc42-architecture-docs-2026.md), 2005, version 9.1 of 2026: a free template for the documentation of software and system architecture

The sources of the design of the channels, in the same order:

1. [Constantine and Lockwood, Software for Use](constantine-usage-centered-1999.md), 1999, read in their papers: usage-centered design, from the task cases to the interaction contexts and their navigation map; behind the InteractionContext and its `supports`
2. [IFML, the Interaction Flow Modeling Language](ifml-interaction-flow-2015.md), version 1.0 of the OMG, 2015: a standard model of the front end, its view containers, components, events, and flows, bound to the domain model; behind the Part and the fields it shows
3. [Frost, Atomic Design](frost-atomic-design-2016.md), 2016: design systems built from atoms to pages, and documented in a pattern library; behind the Component, and the drawing with real content
4. [DTCG, the Design Tokens Format](dtcg-design-tokens-2025.md), 2025.10: a JSON format for design tokens, with the Resolver module for themes and modes; behind the Token and its profiles
