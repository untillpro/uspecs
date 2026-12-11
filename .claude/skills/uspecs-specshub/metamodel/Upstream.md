# Upstream

A link from an item to a TraceableItem upstream of it, written in the `upstreams` field of the item, see [format.md](../format/items.md#upstreams).

## Fields

| Field                    | Written    | Meaning                                                                                                            |
| ------------------------ | ---------- | ------------------------------------------------------------------------------------------------------------------ |
| `id`                     | link       | The qualified ID of a TraceableItem upstream                                                                       |
| `part` (optional)        | sub-bullet | The part of an ExternalSpec, in the numbering of that document, e.g. `Art. 9(1)(c)`, `SC 1.4.3`, `§6.3`, `R-POS-4` |
| `description` (optional) | sub-bullet | Why the link holds                                                                                                 |

## Rules

### Upstream-BR-1: A part only of an ExternalSpec

An upstream has a `part` only when it names an ExternalSpec.

- checked_by: tool
- violation: `- [G-1]` with `- part: 2`
- fix: remove the `part`; a part numbers a document, not a goal

### Upstream-BR-2: How upstreams are written

Upstreams are links separated by commas; an upstream with a `part` or a `description` is a sub-bullet of the link, with only these two below it.

- checked_by: tool
- violation: `- upstreams: G-1 and BR-3`; `- [PRD] part: R-POS-4` on one line
- fix: `- upstreams: [G-1], [BR-3]`; `- [PRD]` with `- part: R-POS-4` below it

### Upstream-BR-3: What it rests on

An item names as upstreams the sources it rests on: the first, in the order that the _index.md of `origins/` gives, that states it, and a later one only where that corrects or makes precise what the first says; never a source it was only checked against, see [Sources](../guides/sources.md).

- checked_by: agent
- violation: a rule taken from the help, with the help, the design, and the codebase as its upstreams, the codebase since the rule was checked against it
- fix: the help alone; and the codebase too, only if it gives what the help does not, such as the limit of 50 lines per bill
