# DesignItem

An item of the design of the product, which says how one of its channels works, apart from what the product does: an [InteractionContext](InteractionContext.md), or an [InteractionDesignComponent](InteractionDesignComponent.md), each of the concrete class that the design system of its channel tells, e.g. an [HTMLInteractionContext](HTMLInteractionContext.md) and an [HTMLComponent](HTMLComponent.md). It is abstract. It is named as a LanguageItem is, its ID a PascalCase name, unique in its container: its channel, for the interaction contexts of the channel and the components of its extension, or its design system, for the components of a design system, by its name; it is always linked by its qualified ID in backticks, e.g. `` [`TableQR/Bill`] ``, `` [`TableQR/BillLines`] ``, `` [`web/PrimaryButton`] ``, so that its name never takes the place of a term of the product. It is traced: its upstreams are the Origins it comes from, such as the code of an app that exists, see [Sources](../guides/sources.md). It is not a term of the language of the product, see [BR-8](../rules/BR-8.md).

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                           | Written | Meaning |
| ------------------------------- | ------- | ------- |
| `progress: Progress` (optional) | bullet  | How far it is, written by hand as no Scenario verifies a design item: `implemented`, once it is built, then `verified` in its place, once someone saw it hold on the real product; none before, see [TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it): that the product is built as it is drawn |
