# Enum types

An enum type has a fixed set of values, written in snake_case. A field of an enum type takes exactly one of them, or, with `+` after its type, one or more, separated by commas, each once, see [SpecificationItem-BR-9](SpecificationItem.md#specificationitem-br-9-the-values-of-the-fields).

- `ExternalSpecKind`: `regulation`, `standard`, `document`, `other`
- `Ending`: `success`, `fail`, `back`
- `Progress`: `partly`, `implemented`, `verified`: how far a [Scenario](Scenario.md), a [UseCase](UseCase.md), or a [ProductGoal](ProductGoal.md) is; a Scenario is never `partly`, and none of them means that it is not implemented, or not known, as it has no Scenario
- `Verdict`: `pass`, `fail`
- `VerificationMethod`: `inspection`, `analysis`, `demonstration`
- `ItemStatus`: `proposed`, `approved`, `deferred`, `rejected`
- `ProblemKind`: `contradiction`, `ambiguity`, `vagueness`, `gap`: the kinds of [semantic problem](../glossary.md#semantic-problem) that SpecsHub handles, one at the start of every open question ([BR-23](../rules/BR-23.md))
- `Operation`: `see`, `change`, `create`, `delete`
- `DeliverableKind`: `web_app`, `mobile_app`, `desktop_app`, `server_app`, `cli`, `library`: what a [Deliverable](Deliverable.md) is: a web app runs in a browser, served from a server or a CDN; a mobile app is installed on a phone or a tablet; a desktop app on a computer; a server app runs on a server or in a cluster, e.g. an executable in a Docker image; a CLI is a command line tool, installed by a package manager; a library is released on its own, with a version that other projects take, e.g. a Go module or a package
