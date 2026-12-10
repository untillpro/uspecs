# DesignItem

An item of the design of the product, which says how one of its channels works, apart from what the product does: a [Shell](Shell.md), an [InteractionContext](InteractionContext.md), or a [DesignComponent](DesignComponent.md). It is abstract. It is named as a LanguageItem is, its ID a PascalCase name, unique in its container: its channel, for the shell, the interaction contexts, and the components of the channel, or the shared design system, `ds`; it is always linked by its qualified ID in backticks, e.g. `` [`TableQR/Bill`] ``, `` [`TableQR/BillLines`] ``, `` [`ds/PrimaryButton`] ``, so that its name never takes the place of a term of the product. It is traced: its upstreams are the Origins it comes from, such as the code of an app that exists, see [Sources](../guides/sources.md). It is not a term of the language of the product, see [BR-8](../rules/BR-8.md).

- extends: [TraceableItem](TraceableItem.md)
