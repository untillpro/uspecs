# Tree

The tree of the side bar, where the analyst finds and picks what to read: the hub and the product shown, with its switch, and its items, which a search by names or by contents, Starred only, or a workset narrows, in place; a pick opens the page of an item or a group, and a right click on a row its menu, Open on Remote (Web).

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-4-1], [UC-4-1a1], [UC-5-1], [UC-5-2], [UC-5-1a1], [UC-7-1], [UC-9-1], [UC-9-2], [UC-9-1a1], [UC-10-1], [UC-10-2], [UC-10-1a1], [UC-10-1b1], [UC-10-1c1], [UC-10-1d1]
- leads_to: [`Window/Item`], [`Window/Collection`], [`Window/Product`]

## Drawing

### Searched by names

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search mode="Names" text="order"></win-spec-search>
  <win-spec-tree product="shop" count="42" match="order" selected="Order" rows="0 | v | Rules, requirements, and knowledge | | 1; 1 | BR | BR-1 | An order goes to one kitchen | approved; 0 | v | Contexts | | 3; 1 | v | sales | | 3; 2 | v | Model | | 2; 3 | E | Order | | approved; 3 | E | OrderLine | | approved; 2 | v | Use cases | | 1; 3 | UC | UC-1 | Place an order | approved"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; E | Order | preview" active="Order" crumbs="shop; Contexts; sales; Model; Order"></win-editor-tabs>
  <win-item-header kind="E" kind-name="Entity" place="CTX | sales" product="shop" file="contexts/sales/model/Order.md:1" item="Order" status="approved" description="An order of a guest, from the menu of one location." fields="owner | {Location}"></win-item-header>
</win-frame>
```

### Searched by contents

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search mode="Contents" text="card"></win-spec-search>
  <win-spec-tree product="shop" count="42" match="card" selected="UC-2" rows="0 | v | Goals and non-goals | | 1; 1 | G | G-1 | Sell online | approved; 2 | line | Guests order and pay by card online | ; 0 | v | Contexts | | 1; 1 | v | payment | | 1; 2 | v | Use cases | | 1; 3 | UC | UC-2 | Pay the order | proposed; 4 | line | 2. Guest pays by card at the checkout | ; 4 | line | Which cards does the shop take? | "></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-2 | preview" active="UC-2" crumbs="shop; Contexts; payment; Use cases; UC-2"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | payment" product="shop" file="contexts/payment/uc/UC-2.md:1" item="UC-2" name="Pay the order" status="proposed" description="A guest pays an order by card at the checkout."></win-item-header>
</win-frame>
```

### A workset

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" active="Checkout" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Checkout" rows="0 | v | Contexts | | 2; 1 | v | payment | | 2; 2 | v | Use cases | | 1; 3 | UC | UC-2 | Pay the order | proposed; 2 | v | Model | | 1; 3 | E | Payment | | proposed; 0 | v | Design | | 1; 1 | v | Channels | | 1; 2 | v | Web | | 1; 3 | IC | Checkout | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; IC | Web/Checkout | preview" active="Web/Checkout" crumbs="shop; Design; Channels; Web; Interaction contexts; Web/Checkout"></win-editor-tabs>
  <win-item-header kind="IC" kind-name="Interaction context" place="CH | Web" product="shop" file="design/channels/Web/ic/Checkout.md:1" item="Web/Checkout" status="proposed" description="Where the guest checks the order and pays it."></win-item-header>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the levels, Starred only, and the worksets of the product, the one shown in the accent, with their menu and a new one, [UC-9-1a1], [UC-10-1], [UC-10-1a1], [UC-10-1b1], [UC-10-1c1], [UC-10-1d1]; shows [`Workset`].name
- [`Window/SpecSearch`]: the search of the tree, by names or by contents, [UC-5-1], [UC-5-1a1]; shows [`Tree`].search
- [`Window/SpecTree`]: the items that the search, Starred only, or the workset shows, in place, with the groups that lead to them open, the text found marked, and the lines found under their item; a pick opens its page, with Ctrl in a new tab, and a star of a row stars it, [UC-4-1], [UC-4-1a1], [UC-5-2], [UC-7-1], [UC-9-1], [UC-9-2], [UC-10-2]; shows [`Item`].status
- [`Window/EditorTabs`]: the preview tab of what was picked
- [`Window/ItemHeader`]: the head of the page of what was picked

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-1]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-1a1]: ../../../../contexts/browse/uc/UC-4.md
[UC-5-1]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-2]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-1a1]: ../../../../contexts/browse/uc/UC-5.md
[UC-7-1]: ../../../../contexts/browse/uc/UC-7.md
[UC-9-1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-2]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-1a1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-10-1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-2]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1a1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1b1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1c1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1d1]: ../../../../contexts/worksets/uc/UC-10.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Product`]: Product.md
[`Workset`]: ../../../../contexts/worksets/model/Workset.md
[`Tree`]: ../../../../contexts/browse/model/Tree.md
[`Item`]: ../../../../contexts/hub/model/Item.md

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-1]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-1a1]: ../../../../contexts/browse/uc/UC-4.md
[UC-5-1]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-2]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-1a1]: ../../../../contexts/browse/uc/UC-5.md
[UC-7-1]: ../../../../contexts/browse/uc/UC-7.md
[UC-9-1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-2]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-1a1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-10-1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-2]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1a1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1b1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1c1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1d1]: ../../../../contexts/worksets/uc/UC-10.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Product`]: Product.md
[`Workset`]: ../../../../contexts/worksets/model/Workset.md
[`Tree`]: ../../../../contexts/browse/model/Tree.md
[`Item`]: ../../../../contexts/hub/model/Item.md
