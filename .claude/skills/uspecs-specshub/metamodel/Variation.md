# Variation

A dimension along which the product behaves differently, e.g. `Market`, whose variants are its values, e.g. `Germany`, `Austria`. Items say where they hold with `applies_in`: the variation, linked, then its variants or groups; an item without it holds everywhere. A variation states no behaviour: the items scoped to its variants do. It is what product line engineering calls a variation point, named as SysML v2 names it. Variations are defined at product level, in `variations/`, and items name them.

- extends: [LanguageItem](LanguageItem.md)

## Fields

| Field                     | Written | Meaning                                                                                                                                                                                                                                                       |
| ------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `variants: Variant+`      | bullet  | Its variants, a sub-bullet each, in PascalCase; a variant nested under another is a region of it, and what holds in the outer one holds in it too; after `: `, words may say which one it is, e.g. `BasqueCountry: the provinces of Araba, Bizkaia, and Gipuzkoa` |
| `groups: Group*`          | bullet  | Named sets of its variants that items scope together, a sub-bullet each, e.g. `Fiscal: Germany, Austria`                                                                                                                                                      |

How the other items name it:

- `applies_in: Scope+`, on BusinessRules, Requirements, Knowledge, and UseCases, after `status`, and on Actors and Contexts, after their other fields: the variation, linked, then its variants or groups in backticks, as a state follows its entity, e.g. ``- applies_in: [`Market`] `Germany`, `Austria` ``. The item holds in any of the values listed, and in the regions within them; with two variations, `; ` separates them, and the item holds where both match
- An extension carries the same bullet, next to its `ending`, and its heading names the variant in words, e.g. `## 4b. In Austria, with a fiscal device, the payment is signed`
- An actor scoped to variants is one that the product deals with there only, and it takes part only where its path runs in them, see [Actor-BR-3](Actor.md#actor-br-3-an-actor-scoped-to-variants-takes-part-only-in-them); a context scoped to variants is a part of the product that exists there only, and its use cases hold within them, see [Context-BR-11](Context.md#context-br-11-its-use-cases-hold-only-within-its-scope)
- An entity holds the variant of its instance in a field typed by the variation, e.g. ``market?: [`Market`]`` of a Location

## Rules

### Variation-BR-1: Its ID names what varies

Its ID names what varies, e.g. `Market`; its variants name the values, e.g. `Austria`.

- checked_by: agent
- violation: a variation `Austria`; a variation `FiscalRules`
- fix: a variation `Market`, with the variant `Austria`

### Variation-BR-2: A value in `applies_in` is a variant or a group of its variation

Every value after a variation in `applies_in` is one of its variants or groups.

- checked_by: tool
- violation: ``applies_in: [`Market`] `France` ``, where `Market` has no variant `France`
- fix: add the variant, or remove the value

### Variation-BR-3: A variant is decided by law or by market, never by a venue

A variant is decided by law or by where the product is sold, and holds for every location in it for as long as the location is there; a setting that a venue chooses, a value that a rule reads, or a state is no variant.

- checked_by: agent
- violation: a variation `SubscriptionStatus`, with the variants `Trial` and `Active`
- fix: no variation; trial and active are states of the subscription, which the rules name

### Variation-BR-4: Every variant and every group is named in an `applies_in`

Every variant is named in the `applies_in` of an item, directly or through a group, and every group is named in the `applies_in` of an item.

- checked_by: tool
- violation: the variant `France`, which no item names
- fix: remove it, or scope to it the items that hold in France only

### Variation-BR-5: It states no behaviour of its own

Its description says what varies, and the words of a variant only which one it is; what differs is stated by the items scoped to it, once ([BR-7](../rules/BR-7.md)).

- checked_by: agent
- violation: `Austria: where a POS signs its operations with a fiscal device`
- fix: `Austria`; the signing is a BusinessRule with ``applies_in: [`Market`] `Austria` ``

### Variation-BR-6: A group lists two or more variants of its own variation

A group lists two or more variants of its own variation, and no group.

- checked_by: tool
- violation: `Fiscal: Germany`; `Fiscal: Germany, Nordic`, where `Nordic` is a group
- fix: scope the items to `Germany`; list the variants of `Nordic` in place of it

### Variation-BR-7: Its variants and its groups are sub-bullets, each a PascalCase name

Its variants are sub-bullets of `variants`, each a PascalCase name, then `: ` and words if any, a region nested under its variant, each name once in the variation; its groups are sub-bullets of `groups`, a PascalCase name, `: `, and the variants it lists, separated by commas. An `applies_in` is the variation, linked, then its values in backticks, separated by commas, with `; ` before another variation, each variation once.

- checked_by: tool
- violation: `- variants: Germany, Austria`; ``- applies_in: `Austria` ``; ``- applies_in: [`Austria`]``
- fix: a sub-bullet per variant; ``- applies_in: [`Market`] `Austria` ``

### Variation-BR-8: A scope by variants is in `applies_in`, not in the description

An item, an actor, or a context that holds in some variants only says so in its `applies_in`; its description does not repeat it.

- checked_by: agent
- violation: an ExternalSystem "A device that signs the payments, in Austria only", with no `applies_in`
- fix: "A device that signs the payments", with ``applies_in: [`Market`] `Austria` ``
