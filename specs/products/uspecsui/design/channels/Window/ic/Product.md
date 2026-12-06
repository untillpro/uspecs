# Product

The Product page, where the analyst starts on a product: its name, the version of specshub that it is written in, its description, and its fields; its items by kind; its problems; and its open questions, of its items, then of the terms of its glossary.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-1-4], [UC-1-2a1], [UC-4-2], [UC-7-2]
- leads_to: [`Window/Item`], [`Window/Collection`], [`Window/Glossary`]

## Drawing

### Opened

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | GL | Glossary | | 8; 0 | > | Origins | | 2; 0 | v | Goals and non-goals | | 2; 1 | G | G-1 | Sell online | approved; 1 | NG | NG-1 | No marketplace | approved; 0 | > | Actors | | 3; 0 | > | Channels | | 1; 0 | > | Knowledge | | 2; 0 | > | Rules and requirements | | 5; 0 | > | Contexts | | 24; 0 | > | Design | | 6"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card." fields="purpose | Sell the menu of each location online; background | The locations take orders by phone today"></win-item-header>
  <win-item-table heading="Items" count="" rows="Goal | 1; Non-goal | 1; Role | 2; Channel | 1; Use case | 4; Entity | 6; Interaction context | 2"></win-item-table>
  <win-item-table heading="Problems" rows=""></win-item-table>
  <win-item-table heading="Open questions" rows="[UC] UC-2 | Which cards does the shop take? TODO(Maxim)"></win-item-table>
</win-frame>
```

### Of a newer specshub

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | GL | Glossary | | 8; 0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Channels | | 1; 0 | > | Contexts | | 24; 0 | > | Design | | 6"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.15" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-item-table heading="Items" count="" rows="Goal | 1; Non-goal | 1; Role | 2; Channel | 1; Use case | 4; Entity | 6; Interaction context | 2"></win-item-table>
  <win-notification message="shop is written in specshub 0.15; uspecsui reads 0.14, and may miss what is new." command="npm install -g uspecsui@latest"></win-notification>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree of the product, at its first level; shows [`Product`].name
- [`Window/EditorTabs`]: the tab of the Product page, [UC-4-2]
- [`Window/ItemHeader`]: names the product and the version of specshub it is written in, with its description and its fields, [UC-1-4], [UC-4-2], [UC-7-2]; shows [`Product`].(name, specshub)
- [`Window/ItemTable`]: its items by kind, its problems, and its open questions, of its items, each by the chip of its item, then of the terms of its glossary, each by the tile of the glossary and the name of its term, which opens the glossary at it, [UC-1-4]; shows [`Product`].(items, problems)
- [`Window/Notification`]: says that uspecsui reads an older specshub, with the command that updates it to copy, [UC-1-2a1]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-1-4]: ../../../../contexts/hub/uc/UC-1.md
[UC-1-2a1]: ../../../../contexts/hub/uc/UC-1.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-7-2]: ../../../../contexts/browse/uc/UC-7.md
[`Window/Item`]: Item.md
[`Window/Glossary`]: Glossary.md
[`Window/Collection`]: Collection.md
[`Product`]: ../../../../contexts/hub/model/Product.md

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-1-4]: ../../../../contexts/hub/uc/UC-1.md
[UC-1-2a1]: ../../../../contexts/hub/uc/UC-1.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-7-2]: ../../../../contexts/browse/uc/UC-7.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Glossary`]: Glossary.md
[`Product`]: ../../../../contexts/hub/model/Product.md
