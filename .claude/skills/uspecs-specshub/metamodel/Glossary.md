# Glossary

The glossary of a specification, `glossary.md` beside its root `README.md`, optional: the important terms that its model does not define, such as a brand, a mode, a document, or an action, for a reader who meets them in its prose or its sources. It is no SpecificationItem, and its [Terms](Term.md) are no items: they have no ID, status, or upstreams, and prose writes a term plainly, with a Markdown link to its heading where that helps, e.g. `[order ahead](../../glossary.md#order-ahead)`. The sentence after its title is the one that `## Contents` of the root says of it.

## Fields

| Field          | Written | Meaning                                                                                                                                                  |
| -------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `terms: Term+` | section | A `###` per term, under the `##` of the section it belongs to: `## Product` first, for the terms of no single context, then a section per context, by its ID |

## Rules

### Glossary-BR-1: Its form

It starts with `# Glossary`; then a `##` per section, `## Product` first, then a context each, by its ID, each once; and a `###` per term, under the `##` of its section, with no heading of its own in its entry.

- checked_by: tool
- violation: `# Terms`; `## Ordering` in a specification whose context is `ordering`; `## Product` after `## payment`; a `###` before the first `##`
- fix: `# Glossary`; `## ordering`; `## Product` first; the term under the `##` of its section

### Glossary-BR-2: Links to its terms

A link to the glossary names the heading of one of its terms or sections, e.g. `glossary.md#open-bill`.

- checked_by: tool
- violation: `[open tab](glossary.md#open-tab)`, and no `### Open tab` in the glossary
- fix: the heading of a term of the glossary, or the term added to it
