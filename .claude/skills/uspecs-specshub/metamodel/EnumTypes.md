# Enum types

An enum type has a fixed set of values, written in snake_case. A field of an enum type takes exactly one of them, or, with `+` after its type, one or more, separated by commas, each once, see [SpecificationItem-BR-9](SpecificationItem.md#specificationitem-br-9-the-value-of-a-field-is-of-the-type-of-the-field).

- `ExternalSpecKind`: `regulation`, `standard`, `document`, `other`
- `Ending`: `success`, `fail`, `back`
- `Progress`: `partly`, `implemented`, `verified`: how far a [Scenario](Scenario.md), a [UseCase](UseCase.md), a [ProductGoal](ProductGoal.md), or an item that no Scenario verifies is; `partly` is of a use case or a goal, whose progress follows from others, and is never written; none of them means that it is not implemented, or not known
- `ItemStatus`: `proposed`, `approved`, `deferred`, `rejected`
- `ProblemKind`: `contradiction`, `ambiguity`, `vagueness`, `gap`: the kinds of [semantic problem](../glossary.md#semantic-problem) that SpecsHub handles, one at the start of every open question ([BR-23](../rules/BR-23.md))
- `Severity`: `high`, `medium`, `low`: how soon an [open question](../glossary.md#open-question) is to be answered: `high`, first, as its answer may change much of its item, or other items; `medium`, next; `low`, last, a detail ([BR-23](../rules/BR-23.md)), while its item is not built whatever it is ([SpecificationItem-BR-12](SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question)); and how much an [Issue](Issue.md) harms: `high`, users or data in production; `medium`, it costs work or risk, and has a way around; `low`, a cleanup
- `Operation`: `see`, `change`, `create`, `delete`
- `DeliverableKind`: `web_app`, `mobile_app`, `desktop_app`, `server_app`, `cli`, `library`, `plugin`, `other`: what a [Deliverable](Deliverable.md) is: a web app runs in a browser, served from a server or a CDN; a mobile app is installed on a phone or a tablet; a desktop app on a computer; a server app runs on a server or in a cluster, e.g. an executable in a Docker image; a CLI is a command line tool, installed by a package manager; a library is released on its own, with a version that other projects take, e.g. a Go module or a package; a plugin is installed in another program, which it extends, e.g. a coding agent, an IDE, or a browser; `other` is none of these, and its description says what it is

## The order of ItemStatus

An item is more decided than another by its status: `approved`, then `proposed`, `deferred`, and `rejected`, see [SpecificationItem-BR-13](SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself).

```datalog
next_status("approved", "proposed").
next_status("proposed", "deferred").
next_status("deferred", "rejected").
more_decided(A, B) :- next_status(A, B).
more_decided(A, C) :- next_status(A, B), more_decided(B, C).
```
