# Model

The page of the model of a Context, or of the product, where the analyst reads what its entities link to: its title, its star, and the text of its index, and, in the section ER diagram, a preview of its ER diagram, with a filter, which opens in a window of its own beside the main one; which entities form one whole is in the tree, where what an entity owns is under it.

- upstreams: [Maxim]
- status: approved
- supports: [UC-4-1], [UC-4-2]
- leads_to: [`Window/Item`]

## Drawing

### A model

```html
<win-frame hub="shop" questions="1" problems="0" stats="1 product · 42 items · 1 deliverable · 2 projects · 2 rules · 0 problems · 1 open question">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="Model" closed="Library; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | v; 2 | > | Goals and non-goals | |; 2 | v | Contexts | |; 3 | v | sales | |; 4 | v | Model | | 8; 5 | E | Cart | | approved | v; 6 | E | CartLine | | approved | -; 5 | VO | Money | | approved | -; 5 | E | Order | | approved | v; 6 | E | OrderLine | | approved | v; 7 | VO | OrderOption | | approved | -; 5 | EN | OrderStatus | | approved | -; 5 | E | Table | | approved | -; 4 | > | Use cases | |; 3 | > | guests | |; 3 | > | menu | |; 3 | > | payment | |; 2 | > | Design | |; 0 | section | Library | | 2; 0 | section | Deliverables | | 1; 0 | section | Projects | | 2"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; folder | Model" active="Model" crumbs="shop; Contexts; sales; Model"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Collection" place="CTX | sales" product="shop" file="contexts/sales/model" name="Model" description="The terms of the language of this context, which its use cases act on."></win-item-header>
  <win-page-section heading="ER diagram">
    <win-er-preview context="sales" entities="Cart; CartLine; Order; OrderLine; Table; guests/Guest; payment/Bill; menu/Article; menu/Choice" links="Cart | Table | table | one; CartLine | menu/Article | article | one; Order | Table | table | one; Order | guests/Guest | guest | opt; Order | payment/Bill | bill | opt; OrderLine | menu/Article | article | one; OrderLine | menu/Choice | options.choice | many"></win-er-preview>
  </win-page-section>
  <win-er-diagram context="sales" entities="Cart; CartLine; Order; OrderLine; Table; guests/Guest; payment/Bill; menu/Article; menu/Choice" links="Cart | Table | table | one; CartLine | menu/Article | article | one; Order | Table | table | one; Order | guests/Guest | guest | opt; Order | payment/Bill | bill | opt; OrderLine | menu/Article | article | one; OrderLine | menu/Choice | options.choice | many" hidden></win-er-diagram>
</win-frame>
```

### Filtered

```html
<win-frame hub="shop" questions="1" problems="0" stats="1 product · 42 items · 1 deliverable · 2 projects · 2 rules · 0 problems · 1 open question">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="Model" closed="Library; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | v; 2 | > | Goals and non-goals | |; 2 | v | Contexts | |; 3 | v | sales | |; 4 | v | Model | | 8; 5 | E | Cart | | approved | v; 6 | E | CartLine | | approved | -; 5 | VO | Money | | approved | -; 5 | E | Order | | approved | v; 6 | E | OrderLine | | approved | v; 7 | VO | OrderOption | | approved | -; 5 | EN | OrderStatus | | approved | -; 5 | E | Table | | approved | -; 4 | > | Use cases | |; 3 | > | guests | |; 3 | > | menu | |; 3 | > | payment | |; 2 | > | Design | |; 0 | section | Library | | 2; 0 | section | Deliverables | | 1; 0 | section | Projects | | 2"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; folder | Model" active="Model" crumbs="shop; Contexts; sales; Model"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Collection" place="CTX | sales" product="shop" file="contexts/sales/model" name="Model" description="The terms of the language of this context, which its use cases act on."></win-item-header>
  <win-page-section heading="ER diagram">
    <win-er-preview context="sales" entities="Cart; CartLine; Order; OrderLine; Table; guests/Guest; payment/Bill; menu/Article; menu/Choice" links="Cart | Table | table | one; CartLine | menu/Article | article | one; Order | Table | table | one; Order | guests/Guest | guest | opt; Order | payment/Bill | bill | opt; OrderLine | menu/Article | article | one; OrderLine | menu/Choice | options.choice | many" filter="OrderLine"></win-er-preview>
  </win-page-section>
  <win-er-diagram context="sales" entities="Cart; CartLine; Order; OrderLine; Table; guests/Guest; payment/Bill; menu/Article; menu/Choice" links="Cart | Table | table | one; CartLine | menu/Article | article | one; Order | Table | table | one; Order | guests/Guest | guest | opt; Order | payment/Bill | bill | opt; OrderLine | menu/Article | article | one; OrderLine | menu/Choice | options.choice | many" hidden></win-er-diagram>
</win-frame>
```

### In its window

```html
<win-frame hub="shop" questions="1" problems="0" stats="1 product · 42 items · 1 deliverable · 2 projects · 2 rules · 0 problems · 1 open question">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="Model" closed="Library; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | v; 2 | > | Goals and non-goals | |; 2 | v | Contexts | |; 3 | v | sales | |; 4 | v | Model | | 8; 5 | E | Cart | | approved | v; 6 | E | CartLine | | approved | -; 5 | VO | Money | | approved | -; 5 | E | Order | | approved | v; 6 | E | OrderLine | | approved | v; 7 | VO | OrderOption | | approved | -; 5 | EN | OrderStatus | | approved | -; 5 | E | Table | | approved | -; 4 | > | Use cases | |; 3 | > | guests | |; 3 | > | menu | |; 3 | > | payment | |; 2 | > | Design | |; 0 | section | Library | | 2; 0 | section | Deliverables | | 1; 0 | section | Projects | | 2"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; folder | Model" active="Model" crumbs="shop; Contexts; sales; Model"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Collection" place="CTX | sales" product="shop" file="contexts/sales/model" name="Model" description="The terms of the language of this context, which its use cases act on."></win-item-header>
  <win-page-section heading="ER diagram">
    <win-er-preview context="sales" entities="Cart; CartLine; Order; OrderLine; Table; guests/Guest; payment/Bill; menu/Article; menu/Choice" links="Cart | Table | table | one; CartLine | menu/Article | article | one; Order | Table | table | one; Order | guests/Guest | guest | opt; Order | payment/Bill | bill | opt; OrderLine | menu/Article | article | one; OrderLine | menu/Choice | options.choice | many" filter="&quot;Order&quot;"></win-er-preview>
  </win-page-section>
  <win-er-diagram context="sales" entities="Cart; CartLine; Order; OrderLine; Table; guests/Guest; payment/Bill; menu/Article; menu/Choice" links="Cart | Table | table | one; CartLine | menu/Article | article | one; Order | Table | table | one; Order | guests/Guest | guest | opt; Order | payment/Bill | bill | opt; OrderLine | menu/Article | article | one; OrderLine | menu/Choice | options.choice | many" filter="&quot;Order&quot;"></win-er-diagram>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open at the model: each entity with what it owns under it, and a value object under the one element that holds it, open at first, the other elements by their names, [UC-4-2]
- [`Window/EditorTabs`]: the tab of the model, with its folder icon, and its breadcrumbs, [UC-4-2]
- [`Window/ItemHeader`]: names the model, its Context, if any, and its folder, with the text of its index, [UC-4-2]
- [`Window/PageSection`]: ER diagram, the section of the preview, which a model with no entity has not, [UC-4-2]
- [`Window/ERPreview`]: the diagram on the page, its filter, its zoom, and the button Open in a window, which alone opens it; a box opens the page of its entity, [UC-4-1]
- [`Window/ERDiagram`]: the diagram in its window, its own filter, and its zoom; a box opens the page of its entity in the main window, [UC-4-1]

[Maxim]: ../../../../origins/Maxim.md
[UC-4-1]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[`Window/Item`]: Item.md
