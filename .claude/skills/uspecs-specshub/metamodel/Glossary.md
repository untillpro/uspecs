# Glossary

The glossary of a specification, `glossary.md` beside its root `_index.md`, optional: the important terms that its model does not define, such as a brand, a mode, a document, or an action, for a reader who meets them in its prose or its sources. It is no SpecificationItem, and its [Terms](Term.md) are no items: they have no ID, status, or upstreams, and prose writes a term plainly, with a Markdown link to its heading where that helps, e.g. `[order ahead](../../glossary.md#order-ahead)`. The sentence after its title is the one that `## Contents` of the root says of it. A glossary may instead take the glossary of an ExternalSpec whole, by its link alone, and then has no terms of its own ([Glossary-BR-3](#glossary-br-3-a-glossary-that-takes-another-whole-holds-its-link-alone)).

## Fields

| Field          | Written | Meaning                                                                                                                                                  |
| -------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `terms: Term*` | section | A `###` per term, under the `##` of the section it belongs to: `## Product` first, for the terms of no single context, then a section per context, by its ID; none when it takes an external glossary whole |
| `taken: link?` | description | The link of the glossary of an ExternalSpec that it takes whole, alone on a line after its description, e.g. `[The glossary of uspecs-specshub](../../../.claude/skills/uspecs-specshub/glossary.md)` ([Glossary-BR-3](#glossary-br-3-a-glossary-that-takes-another-whole-holds-its-link-alone)) |

## Rules

### Glossary-BR-1: It holds a `##` section for the product and for each context, and a `###` per term

It starts with `# Glossary`, then its description; then, unless it takes an external glossary whole ([Glossary-BR-3](#glossary-br-3-a-glossary-that-takes-another-whole-holds-its-link-alone)), a `##` per section, `## Product` first, then a context each, by its ID, each once; and a `###` per term, under the `##` of its section, with no heading of its own in its entry.

- checked_by: tool
- violation: `# Terms`; `## Ordering` in a specification whose context is `ordering`; `## Product` after `## payment`; a `###` before the first `##`
- fix: `# Glossary`; `## ordering`; `## Product` first; the term under the `##` of its section

### Glossary-BR-2: A link to it names the heading of a term or of a section

A link to the glossary names the heading of one of its terms or sections, e.g. `glossary.md#open-bill`, or, when it takes an external glossary whole, a heading of that glossary.

- checked_by: tool
- violation: `[open tab](glossary.md#open-tab)`, and no `### Open tab` in the glossary
- fix: the heading of a term of the glossary, or the term added to it

### Glossary-BR-3: A glossary that takes another whole holds its link alone

A glossary may take the glossary of an ExternalSpec of the specification whole, rather than link its terms one by one: it is then its title, `# Glossary`, its description, and the link of that glossary alone on a line, e.g. `[The glossary of uspecs-specshub](../../../.claude/skills/uspecs-specshub/glossary.md)`, with no section or term of its own. The link names `glossary.md` under the `url` of the ExternalSpec, with no anchor, as a term links a heading there ([Term-BR-4](Term.md#term-br-4-a-term-of-an-external-glossary-links-its-heading-there-alone)): either a folder of the same repository, by a relative path, to a file that exists, or a URL at its commit, of which the link is a part, checked by its prefix alone. A link to a heading of the glossary, `glossary.md#<anchor>`, then names a heading of the glossary taken, if it is a relative one ([Glossary-BR-2](#glossary-br-2-a-link-to-it-names-the-heading-of-a-term-or-of-a-section)).

- checked_by: tool
- violation: the link, and `## Product` with terms under it; `[The glossary](https://github.com/example/specs/blob/main/glossary.md)`, at no commit and of no ExternalSpec; `[The glossary](../../../.claude/skills/uspecs-specshub/glossary.md#checker)`, a heading rather than the glossary
- fix: the link alone, or the terms alone; an ExternalSpec, e.g. `SPECSHUB` with `- url: ../../../.claude/skills/uspecs-specshub`, and the link under it; the link of the file, `glossary.md`
