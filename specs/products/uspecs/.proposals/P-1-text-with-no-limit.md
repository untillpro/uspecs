# P-1: A text with no limit

## Problem

A text that uspecsui does not bound, one that it reads from the files of a specification, or that a person types, has no type: a built-in `string` or `text` needs its limit.

- Seen in: the texts of 15 elements that uspecsui reads from the files of a specification, or that a person types: `Chat`, `Component`, `Deliverable`, `Item`, `OpenQuestion`, `Panel`, `Problem`, `Product`, `Project`, `Rule`, `RuleSet`, `Subsystem`, `Term`, `Tree`, and `Workset`, e.g. `name` of `Workset`, `specshub` of `Product`, and `body` of `Item`; the name of a folder, 255 characters on Windows, and the log of a day, 5 MB, are real limits
- Rule: uspecs-specshub/Attribute-BR-2, and the built-in types `string(n)` and `text(n)`, each with its limit, so that no value is unbounded
- Met in: specshub 0.7

## Before

The workaround, as the specification has it: a limit that uspecsui does not enforce, `string(255)`, `string(40)`, `string(20)`, or `text(2000)`; its only real limits are the name of a folder, 255 characters on Windows, and the log of a day, 5 MB. A reader takes the number for a limit of the product.

```markdown
- name: string(255), as typed
```

```markdown
- specshub?: string(20), the version of SpecsHub that it is written in, as the `hub.yml` of its hub names it, or, when no hub names the product, the frontmatter of its `_index.md`
```

```markdown
- question: text(2000)
- proposed?: text(2000), the answer after `Proposed:`
```

## After

The same fields once the model changes: the type says that the product sets no limit.

```markdown
- name: string, as typed
```

```markdown
- specshub?: string, the version of SpecsHub that it is written in, as the `hub.yml` of its hub names it, or, when no hub names the product, the frontmatter of its `_index.md`
```

```markdown
- question: text
- proposed?: text, the answer after `Proposed:`
```

## Change

`string` and `text` with no limit, built-in types for a text that the product keeps or shows as others write it, and sets no limit on; Attribute-BR-2 and `metamodel/BuiltInTypes.md` allow them, and a limit stays required where the product sets one, or an external system does.
