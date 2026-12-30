# Upstream

A link from an item to a TraceableItem upstream of it, written in the `upstreams` field of the item, see [format.md](../format/items.md#upstreams).

## Fields

| Field                    | Written    | Meaning                                                                                                            |
| ------------------------ | ---------- | ------------------------------------------------------------------------------------------------------------------ |
| `id`                     | link       | The qualified ID of a TraceableItem upstream                                                                       |
| `part` (optional)        | sub-bullet | The part of an ExternalSpec, in the numbering of that document, e.g. `Art. 9(1)(c)`, `SC 1.4.3`, `§6.3`, `R-POS-4` |
| `description` (optional) | sub-bullet | Why the link holds, when that is not obvious, see below                                                            |
| `contradicts` (optional) | sub-bullet | The contradictions of a Normative item with an ExternalSpec, a sub-bullet each: what the source says, then, after `; `, why the item departs from it |

A `description` is written only when the reason of the link is not obvious: when the text of the item does not show how it serves the item upstream, and always when an item serves two goals, as each has a reason of its own, e.g. a requirement "Like the till that the staff know" under "Economical", "what is known needs no design of our own", and under "Learnable", "whoever knows the till has little to learn".

The order has a meaning for an item that refines several of its kind: its main parent is the first of them, see [Refinement](../glossary.md#refinement).

## Rules

### Upstream-BR-1: Only an upstream that is an ExternalSpec has a `part`

```datalog
error("Upstream-BR-1", X) :- upstream_part(X, U), type(U, "TraceableItem"), not type(U, "ExternalSpec").
why("Upstream-BR-1", X, "its upstream {} has a `part`, which only an ExternalSpec has", U) :- upstream_part(X, U), type(U, "TraceableItem"), not type(U, "ExternalSpec").
```

- checked_by: tool
- violation: `- [G-1]` with `- part: 2`
- fix: remove the `part`; a part numbers a document, not a goal

### Upstream-BR-2: Upstreams are links separated by commas, or sub-bullets with their fields

Upstreams are links separated by commas; an upstream with a `part`, a `description`, or a `contradicts` is a sub-bullet, its link, with only these three below it, each once.

- checked_by: tool
- violation: `- upstreams: G-1 and BR-3`; `- [PRD] part: R-POS-4` on one line
- fix: `- upstreams: [G-1], [BR-3]`; `- [PRD]` with `- part: R-POS-4` below it

### Upstream-BR-3: An item names as upstreams the sources it rests on

An item names as upstreams the sources it rests on: the first, in the order that the _index.md of `origins/` gives, that states it, and another one only where that corrects or makes precise what the first says, or where the item departs from it and says so in `contradicts` ([Upstream-BR-4](#upstream-br-4-a-contradiction-with-a-source-is-stated)); never a source it was only checked against, see [Sources](../guides/sources.md). The rule is about its Origins: a ProductGoal that the item names so as to reach one ([TraceableItem-BR-4](TraceableItem.md#traceableitem-br-4-every-item-of-productnormative-reaches-a-goal)) stands beside the source it rests on, and is no second source.

- checked_by: agent
- violation: a rule taken from the help, with the help, the design, and the codebase as its upstreams, the codebase since the rule was checked against it
- fix: the help alone; and the codebase too, only if it gives what the help does not, such as the limit of 50 lines per bill

### Upstream-BR-4: A contradiction with a source is stated

A [Normative](Normative.md) item that departs from an ExternalSpec it names says so in `contradicts` of that upstream, a sub-bullet per [contradiction](../glossary.md#contradiction-with-a-source): what the source says, then, after `; `, why the item departs from it. It is a decision, approved with the item, and no open question. No other item has it, and no other upstream. The tool checks its form alone; whoever writes the item, with the source at hand, sees to the rest, and a check, which reads no source, does not look for a contradiction left out.

- checked_by: tool, partly
- violation: "A QR code expires after 12 hours", with the upstream PRD, which says 24, and no word of it; `- contradicts: 24 hours` on one line; `contradicts` under `[JaneDoe]`, or in a use case
- fix: `- [PRD]` with `- contradicts:` below it, and `- R-QR-9 says 24 hours; no table is served for longer than 12` below that
