# EntityGroup

A named set of Entities of one context that use cases manage together, or that entity grants cover together, e.g. `MenuItems`, with `Article` and `Course`. A step and an outcome link it as they link an Entity, and an outcome that names it stands for one of its Entities, e.g. `new [`MenuItems`]` for a new article or a new course. A context may have several groups; which Entities make a group is a decision of the product.

- extends: [ModelElement](ModelElement.md)

## Fields

| Field                    | Written | Meaning                                                                                                          |
| ------------------------ | ------- | ---------------------------------------------------------------------------------------------------------------- |
| `members: ModelElement+` | bullet  | Its Entities, two or more, of its own context, see [EntityGroup-BR-1](#entitygroup-br-1-its-members-are-two-or-more-entities-of-its-context) |

## Rules

### EntityGroup-BR-1: Its members are two or more Entities of its context

Its members are two or more Entities of its own context, each named once, so that a use case that writes the group changes its home context only, see [ActionStep-BR-4](ActionStep.md#actionstep-br-4-it-changes-its-home-context-only).

- checked_by: tool
- violation: `- members: [`Article`]`; `- members: [`Article`], [`billing/Invoice`]`; `- members: [`Article`], [`Allergen`]`, where `Allergen` is an Enum
- fix: `- members: [`Article`], [`Course`]`

### EntityGroup-BR-2: Its name is a plural or collective noun for its members

Its name is a plural or collective noun for its members, with no prefix or suffix, e.g. `MenuItems`, never `MenuGroup`.

- checked_by: agent
- violation: `# ArticleGroup: Article group`
- fix: `# MenuItems: Menu items`
