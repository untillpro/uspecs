# InteractionDesignSystem

The components that channels draw with, and what they share, such as the tokens of a UI: of any medium, a screen, an API, or a game. It is a folder named by the design system, in lowercase kebab-case: of the product, `design/ds/<name>/`, or of the [Library](LibrarySpecification.md) of the workspace, `design-systems/<name>/`, which a product takes by its name, see [ProductDesign](ProductDesign.md); a product may have several, a folder each. Its `_index.md` says its class in `- type:`, the name of a concrete class of the MetaModel under InteractionDesignSystem, e.g. `HTMLDesignSystem` ([BR-24](../rules/BR-24.md)), then its foundations as its body, and `## Contents`. A channel names the one it draws with, and may extend it in `ds/` of its folder, see [ChannelDesign](ChannelDesign.md). It is abstract, and neither a SpecificationItem nor traced; its components are items, qualified by its name, e.g. `` [`web/PrimaryButton`] ``.

Each concrete class says in the MetaModel the class of the interaction contexts of a channel that draws with it, `supports`, which no file writes: the checker reads it through the channel, its design system, and the class of that, and checks each interaction context by the fields and the rules of that class.

## Fields

| Field                                           | Written | Meaning                                                                                                                                       |
| ----------------------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `type`                                          | bullet  | Its class, the name of a concrete class of the MetaModel under InteractionDesignSystem, e.g. `- type: HTMLDesignSystem`                      |
| `supports: InteractionContext`                  | class   | The class of the interaction contexts of a channel that draws with it, said by its class in the MetaModel, e.g. [HTMLInteractionContext](HTMLInteractionContext.md) |
| `components: Grouped<InteractionDesignComponent>` | folder | `components/`, a file per component, a [Grouped](Grouped.md), and its `_index.md`, which indexes them                                       |

## Rules

### InteractionDesignSystem-BR-1: One of the Library links no product

A design system of the [Library](LibrarySpecification.md), `design-systems/<name>/`, which several products may take, links no item of a product, from its `_index.md` or its components: no upstream, no channel, no use case; a component says what it is read from by the origins of the Library alone, `[library/<ID>]` ([LibrarySpecification-BR-5](LibrarySpecification.md#libraryspecification-br-5-its-origins-are-what-its-design-systems-are-read-from)); what a product needs of it is in the channel design of the product, or in its extension.

- checked_by: tool
- violation: `- upstreams: [ProductManagement]` in a component of `library/design-systems/shop/`, linking an origin of `ordering`
- fix: the upstream as an origin of the Library, `[library/ProductManagement]`, the upstream removed, or the component moved into the extension of the channel that needs it, `ds/` of its folder
