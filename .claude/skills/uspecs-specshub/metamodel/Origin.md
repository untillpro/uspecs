# Origin

Who or what a TraceableItem comes from: a [Stakeholder](Stakeholder.md), a [TargetGroup](TargetGroup.md), or an [ExternalSpec](ExternalSpec.md). It is always upstream, and its ID is its name.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field       | Written | Meaning                                                                                                    |
| ----------- | ------- | ---------------------------------------------------------------------------------------------------------- |
| `upstreams` | never   | An Origin has no upstreams                                                                                 |
| `type`      | bullet  | `Stakeholder`, `TargetGroup`, or `ExternalSpec`, which its folder `origins/` does not tell, see [BR-24](../rules/BR-24.md) |

## Rules

### Origin-BR-1: It has no upstreams

```datalog
error("Origin-BR-1", X) :- type(X, "Origin"), upstream(X, U).
why("Origin-BR-1", X, "an Origin has no upstreams, and it names {}", U) :- type(X, "Origin"), upstream(X, U).
```

- checked_by: tool
- violation: `- upstreams: [G-1]` in `origins/PRD.md`
- fix: remove the field; the items that come from PRD have it as their upstream
