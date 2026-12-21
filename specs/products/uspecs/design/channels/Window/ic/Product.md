# Product

The Product page, where the analyst starts on a product: its name, the version of SpecsHub that it is written in, its description, and its fields; then its sections, under a bar of them: Goals, the section that it is about, how far the product is implemented, its goals, each opening to its use cases, and a use case to its Scenarios; its format errors; and its open questions, of its items, then of the terms of its glossary.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-1-4], [UC-1-2a1], [UC-4-2], [UC-7-2]
- leads_to: [`Window/Item`], [`Window/Collection`], [`Window/Glossary`]

## Drawing

### Opened

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | v | Goals and non-goals | | 2; 1 | G | G-1 | Sell online | approved partly; 1 | NG | NG-1 | No marketplace | approved; 0 | > | Actors | | 3; 0 | > | Channels | | 1; 0 | > | Knowledge | | 2; 0 | > | Rules and requirements | | 5; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card." fields="purpose | Sell the menu of each location online; background | The locations take orders by phone today"></win-item-header>
  <win-page-sections sections="Goals | 1; Format errors | 0; Open questions | 1" emphasis="Goals"></win-page-sections>
  <win-page-section heading="Goals" count="1" emphasis>
    <win-progress-list summary="6 | 1 | 1 | 1 | 1 | 2" rows="0 | goal | partly | [G] G-1 | Sell online | | 2 of 5 use cases | partly, none, none, implemented, verified; 1 | use-case | partly | [UC] UC-1 | Place an order | 1 verified · 1 path without a Scenario | 3 of 4 Scenarios; 2 | check | implemented | [SC] SC-1 | A guest places an order | implemented | | main, R1; 2 | check | verified | [SC] SC-2 | An article sells out while the guest orders | verified | | 1a; 2 | check | implemented | [SC] SC-3 | The guest changes the order | implemented | | 2a; 2 | check | open | [SC] SC-4 | The kitchen does not take the order | not implemented | | 3a; 2 | check aside | none | | The guest leaves the page | no Scenario | | *a; 1 | use-case | none | [UC] UC-2 | Pay the order | proposed | no Scenarios; 1 | use-case | none | [UC] UC-3 | Change an order | proposed | no Scenarios; 1 | use-case | implemented | [UC] UC-4 | Refund an order | 1 verified | 2 of 2 Scenarios; 2 | check | verified | [SC] SC-5 | A manager refunds an order | verified | | main; 2 | check | implemented | [SC] SC-6 | The provider refuses the refund | implemented | | 2a; 1 | use-case | verified | [UC] UC-5 | Save a card | | 1 of 1 Scenario; 2 | check | verified | [SC] SC-7 | A guest saves a card while paying | verified | | main; 0 | goal | none | | Use cases of no goal | | 0 of 1 use case | open; 1 | use-case | open | [UC] UC-6 | Export the orders of a day | | 0 of 1 Scenario; 2 | check | open | [SC] SC-8 | The accountant exports a day | not implemented | | main; 1 | use-case aside | partly | [UC] UC-7 | From the menu to the meal | journey | 1 of 3 use cases"></win-progress-list>
  </win-page-section>
  <win-page-section heading="Format errors" count="0">
    <win-item-table heading="Format errors" rows=""></win-item-table>
  </win-page-section>
  <win-page-section heading="Open questions" count="1">
    <win-item-table heading="Open questions" head="Item | ID | Severity | Question" rows="[UC] UC-2 | Q-3 | high | {Maxim}: which cards does the shop take?"></win-item-table>
  </win-page-section>
</win-frame>
```

### A goal and a use case opened

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | v | Goals and non-goals | | 2; 1 | G | G-1 | Sell online | approved partly; 1 | NG | NG-1 | No marketplace | approved; 0 | > | Actors | | 3; 0 | > | Channels | | 1; 0 | > | Knowledge | | 2; 0 | > | Rules and requirements | | 5; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card." fields="purpose | Sell the menu of each location online; background | The locations take orders by phone today"></win-item-header>
  <win-page-sections sections="Goals | 1; Format errors | 0; Open questions | 1" emphasis="Goals"></win-page-sections>
  <win-page-section heading="Goals" count="1" emphasis>
    <win-progress-list summary="6 | 1 | 1 | 1 | 1 | 2" rows="0 | goal | partly | [G] G-1 | Sell online | | 2 of 5 use cases | partly, none, none, implemented, verified; 1 | use-case | partly | [UC] UC-1 | Place an order | 1 verified · 1 path without a Scenario | 3 of 4 Scenarios; 2 | check | implemented | [SC] SC-1 | A guest places an order | implemented | | main, R1; 2 | check | verified | [SC] SC-2 | An article sells out while the guest orders | verified | | 1a; 2 | check | implemented | [SC] SC-3 | The guest changes the order | implemented | | 2a; 2 | check | open | [SC] SC-4 | The kitchen does not take the order | not implemented | | 3a; 2 | check aside | none | | The guest leaves the page | no Scenario | | *a; 1 | use-case | none | [UC] UC-2 | Pay the order | proposed | no Scenarios; 1 | use-case | none | [UC] UC-3 | Change an order | proposed | no Scenarios; 1 | use-case | implemented | [UC] UC-4 | Refund an order | 1 verified | 2 of 2 Scenarios; 2 | check | verified | [SC] SC-5 | A manager refunds an order | verified | | main; 2 | check | implemented | [SC] SC-6 | The provider refuses the refund | implemented | | 2a; 1 | use-case | verified | [UC] UC-5 | Save a card | | 1 of 1 Scenario; 2 | check | verified | [SC] SC-7 | A guest saves a card while paying | verified | | main; 0 | goal | none | | Use cases of no goal | | 0 of 1 use case | open; 1 | use-case | open | [UC] UC-6 | Export the orders of a day | | 0 of 1 Scenario; 2 | check | open | [SC] SC-8 | The accountant exports a day | not implemented | | main; 1 | use-case aside | partly | [UC] UC-7 | From the menu to the meal | journey | 1 of 3 use cases" open="G-1; UC-1"></win-progress-list>
  </win-page-section>
  <win-page-section heading="Format errors" count="0">
    <win-item-table heading="Format errors" rows=""></win-item-table>
  </win-page-section>
  <win-page-section heading="Open questions" count="1">
    <win-item-table heading="Open questions" head="Item | ID | Severity | Question" rows="[UC] UC-2 | Q-3 | high | {Maxim}: which cards does the shop take?"></win-item-table>
  </win-page-section>
</win-frame>
```

### Of a newer SpecsHub

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Channels | | 1; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.15" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-notification message="shop is written in SpecsHub 0.15; uspecsui reads 0.14, and may miss what is new." command="npm install -g uspecsui@latest"></win-notification>
</win-frame>
```

### Zoomed

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Channels | | 1; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-zoom-bubble zoom="125"></win-zoom-bubble>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree of the product, at its first level; shows [`Product`].name
- [`Window/EditorTabs`]: the tab of the Product page, [UC-4-2]
- [`Window/ItemHeader`]: names the product and the version of SpecsHub it is written in, with its description and its fields, [UC-1-4], [UC-4-2], [UC-7-2]; shows [`Product`].(name, specshub)
- [`Window/PageSections`]: its sections, Goals, Format errors, and Open questions, each with its count, over the page as it scrolls, [UC-4-2]
- [`Window/PageSection`]: a section of it, Goals first, the one that it is about, folded by a click on its head, [UC-4-2]
- [`Window/ProgressList`]: how far the product is implemented: what its use cases come to, then its goals, each with its sign, its bar, and its count, a click opening it to its use cases, and a use case to its Scenarios, and last the use cases of no goal, [UC-4-2]; shows [`Item`].progress
- [`Window/ItemTable`]: its format errors, and its open questions, but the decisions: of its items, each by the chip of its item, its ID, and its severity, then of the terms of its glossary, each by the tile of the glossary and the name of its term, which opens the glossary at it, [UC-1-4]; shows [`Product`].problems
- [`Window/Notification`]: says that uspecsui reads an older SpecsHub, with the command that updates it to copy, [UC-1-2a1]
- [`Window/ZoomBubble`]: the zoom of the window as it changes, over any page, with Reset, [R-UX-3]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-1-4]: ../../../../contexts/hub/uc/UC-1.md
[UC-1-2a1]: ../../../../contexts/hub/uc/UC-1.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-7-2]: ../../../../contexts/browse/uc/UC-7.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Glossary`]: Glossary.md
[`Product`]: ../../../../contexts/hub/model/Product.md
[`Item`]: ../../../../contexts/hub/model/Item.md
[R-UX-3]: ../../../../normative/R-UX-3.md
