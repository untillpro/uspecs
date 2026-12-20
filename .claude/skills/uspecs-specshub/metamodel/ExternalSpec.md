# ExternalSpec

A source that items rest on, outside the specification, see [Sources](../guides/sources.md): a regulation, a standard, the documentation of a vendor, an earlier specification such as PRD 1.0, the help or the design documentation of the product, or a repository of its codebase.

- extends: [Origin](Origin.md)

## Fields

| Field                    | Written | Meaning                                                                       |
| ------------------------ | ------- | ----------------------------------------------------------------------------- |
| `kind: ExternalSpecKind` | bullet  | `regulation`, `standard`, `document`, or `other`                              |
| `version` (optional)     | bullet  | The edition that the specification relies on, e.g. `1169/2011`, `2.1`, `1.0`; of a repository, its short commit, see [ExternalSpec-BR-3](#externalspec-br-3-a-repository-is-an-externalspec-at-its-commit) |
| `issuer` (optional)      | bullet  | Who publishes it, e.g. "European Union", "W3C", "a payment provider"                       |
| `url` (optional)         | bullet  | Where to read it; of a repository, its tree at the full commit; of a source in the same repository, a relative path from the root of the specification, e.g. `../../../.claude/skills/uspecs-specshub` |

A requirement with two upstreams, one of them a part of an ExternalSpec:

```text
R-38  Allergen information is shown for every article
  upstream  EU-FIC  part: Art. 9(1)(c)  description: allergens of prepared food must be shown
  upstream  PRD     part: R-POS-4
```

## Rules

### ExternalSpec-BR-1: Its ID has no version

Its ID is a short uppercase name without the version, e.g. `GDPR`, `EU-FIC`, `WCAG`, `PRD`; a new edition changes `version`, not the ID.

- checked_by: agent
- violation: `PRD-1-0`
- fix: `PRD`, with `- version: 1.0`

### ExternalSpec-BR-2: An item names it as an upstream

An ExternalSpec is an Origin once an item rests on it, and names it as an upstream; a source that was read, but that no item cites, is listed under Sources of `.coverage.md`, with its version or commit, and becomes an ExternalSpec with the first item that rests on it, see [Sources](../guides/sources.md).

- checked_by: tool
- violation: `origins/BACKEND.md`, an ExternalSpec that no item names as an upstream
- fix: remove it, and list the repository with its commit under Sources of `.coverage.md`; or give the item that rests on it its upstream

### ExternalSpec-BR-3: A repository is an ExternalSpec at its commit

A codebase, or documentation kept as code, is an ExternalSpec per repository: its `version` is the short commit that the specification relies on, its `url` the tree of the repository at the full commit, and the `part` of an upstream a path at that commit; moving to a newer commit changes `version` and `url`, not the ID.

- checked_by: agent
- violation: `CODEBASE`, one ExternalSpec for a codebase in three repositories, with the date of the baseline as its version
- fix: `BACKEND`, `POS-APP`, and `PORTAL`, an ExternalSpec each, made as items rest on them, e.g. `- version: 3f2a9c1` and `- url: https://github.com/example/backend/tree/3f2a9c1d…`, and `- part: services/payments/refund.go` in the upstream of an item
