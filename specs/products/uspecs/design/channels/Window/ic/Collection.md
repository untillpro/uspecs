# Collection

The page of a collection, a topic, or a Context, where the analyst reads what it holds: its kind, the Context it is of, and its folder; its title and its star; the text of its index; and its topics, each with the first sentence of what it holds and its number of items; not its items, which the tree shows.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-4-2]
- leads_to: [`Window/Item`], [`Window/Feature`]

## Drawing

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Goals and non-goals | | 2; 0 | v | Contexts | | 24; 1 | > | sales | | 14; 1 | > | payment | | 10; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; folder | Contexts" active="Contexts" crumbs="shop; Contexts"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Collection" file="contexts" name="Contexts" description="A Context is a part of the product with a language of its own, and the use cases and the model that speak it."></win-item-header>
  <win-item-table heading="Contexts" count="2" rows="[CTX] sales | Guests order from the menu of a location. | 14; [CTX] payment | Guests pay the bill by card. | 10"></win-item-table>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open at the collection, with its topics, where its items are
- [`Window/EditorTabs`]: the tab of the collection, with its folder icon, and its breadcrumbs, [UC-4-2]
- [`Window/ItemHeader`]: names the collection, its Context, if any, and its folder, with the text of its index, [UC-4-2]
- [`Window/ItemTable`]: its topics, each with its name, the first sentence of what it holds, and its number of items, [UC-4-2]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[`Window/Item`]: Item.md
[`Window/Feature`]: Feature.md
