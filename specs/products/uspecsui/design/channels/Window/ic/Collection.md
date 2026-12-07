# Collection

The page of a collection, a topic, or a Context, where the analyst reads what it holds: its kind, the Context it is of, and its folder; its title and its star; the text of its index; its topics, each with the first sentence of what it holds; and its items, each with its name, its kind, and its status.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-4-2]
- leads_to: [`Window/Item`]

## Drawing

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Goals and non-goals | | 2; 0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | > | Model | | 6; 2 | v | Use cases | | 2; 3 | UC | UC-1 | Place an order | approved; 3 | UC | UC-2 | Pay the order | proposed; 1 | > | payment | | 10; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; folder | Use cases" active="Use cases" crumbs="shop; Contexts; sales; Use cases"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Collection of" place="CTX | sales" file="contexts/sales/uc" name="Use cases" description="A use case is a goal of an actor that the product serves, by the steps of its paths."></win-item-header>
  <win-item-table heading="Items" head="ID | Name | Type | Status" rows="[UC] UC-1 | Place an order | Use case | (approved); [UC] UC-2 | Pay the order | Use case | (proposed)"></win-item-table>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open down to the collection
- [`Window/EditorTabs`]: the tab of the collection, with its folder icon, and its breadcrumbs, [UC-4-2]
- [`Window/ItemHeader`]: names the collection, its Context, and its folder, with the text of its index, [UC-4-2]
- [`Window/ItemTable`]: its topics and its items, each with its name, its kind, and its status, [UC-4-2]; shows [`Item`].status

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Item`]: ../../../../contexts/hub/model/Item.md

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[`Window/Item`]: Item.md
[`Item`]: ../../../../contexts/hub/model/Item.md
