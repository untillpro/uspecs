# Panel

The panel under the editor, where the analyst goes through the open questions and the problems of the hub, whatever the tree shows, all of them or those of one specification that its filter names, and reads the log of uspecsui: a tab each, opened from the header of the window.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs, src/log.rs
- status: approved
- supports: [UC-11-1], [UC-11-2], [UC-11-3], [UC-11-4], [UC-11-1a1], [UC-11-4a1], [UC-11-4a2], [UC-12-1], [UC-12-2], [UC-12-2a1]
- leads_to: [`Window/Item`], [`Window/Glossary`]

## Drawing

### Open questions

```html
<win-frame product="shop" questions="3" problems="1" panel="Open questions" stats="42 items · 1 problem · 3 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-2" rows="0 | v | Contexts | | 24; 1 | v | payment | | 10; 2 | v | Use cases | | 1; 3 | UC | UC-2 | Pay the order | proposed; 2 | v | Model | | 2; 3 | E | Payment | | proposed; 3 | E | Refund | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-2" active="UC-2" crumbs="shop; Contexts; payment; Use cases; UC-2"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | payment" product="shop" file="contexts/payment/uc/UC-2.md:1" item="UC-2" name="Pay the order" status="proposed" description="A guest pays an order by card at the checkout."></win-item-header>
  <win-panel tab="Open questions" lines="[GL] Course | ambiguity | Maxim | Is a course a group of articles or a moment of the meal?; [UC] UC-2 | gap | Maxim | Which cards does the shop take?; [E] Refund | ambiguity | Maxim | Is a refund a payment of its own?"></win-panel>
</win-frame>
```

### An open question, right-clicked

```html
<win-frame product="shop" questions="3" problems="1" panel="Open questions" stats="42 items · 1 problem · 3 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-2" rows="0 | v | Contexts | | 24; 1 | v | payment | | 10; 2 | v | Use cases | | 1; 3 | UC | UC-2 | Pay the order | proposed; 2 | v | Model | | 2; 3 | E | Payment | | proposed; 3 | E | Refund | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-2" active="UC-2" crumbs="shop; Contexts; payment; Use cases; UC-2"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | payment" product="shop" file="contexts/payment/uc/UC-2.md:1" item="UC-2" name="Pay the order" status="proposed" description="A guest pays an order by card at the checkout."></win-item-header>
  <win-panel tab="Open questions" lines="[GL] Course | ambiguity | Maxim | Is a course a group of articles or a moment of the meal?; [UC] UC-2 | gap | Maxim | Which cards does the shop take?; [E] Refund | ambiguity | Maxim | Is a refund a payment of its own?"></win-panel>
  <win-context-menu items="Copy; Copy All Shown (3)"></win-context-menu>
</win-frame>
```

### Problems

```html
<win-frame product="shop" questions="3" problems="1" panel="Problems" stats="42 items · 1 problem · 3 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-1" rows="0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | v | Use cases | | 2; 3 | UC | UC-1 | Place an order | approved; 3 | UC | UC-3 | Change an order | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-3" active="UC-3" crumbs="shop; Contexts; sales; Use cases; UC-3"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | sales" product="shop" file="contexts/sales/uc/UC-3.md:1" item="UC-3" name="Change an order" status="proposed" description="A guest changes an order before the kitchen starts it."></win-item-header>
  <win-panel tab="Problems" lines="contexts/sales/uc/UC-3.md:15 | BR-9 | a step names Waiter, who is no actor of the use case"></win-panel>
</win-frame>
```

### Output

```html
<win-frame product="shop" questions="1" problems="0" panel="Output" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-panel tab="Output" lines="2026-12-01 16:06:17.803 | INFO | uspecsui 0.7.0, C:\work\shop\products, github.com/acme/shop, products; 2026-12-01 16:06:18.217 | INFO | read shop: 31 files in 12 ms, 42 items, 0 problems, SpecsHub 0.14; 2026-12-01 16:09:41.020 | WARN | npm could not be reached: the connection timed out"></win-panel>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, which leaves what the panel lists as it is
- [`Window/SpecTree`]: the tree, the counts of whose rows write their specification into the filter of the panel
- [`Window/EditorTabs`]: the tab of the page open
- [`Window/ItemHeader`]: the head of the page open
- [`Window/PanelTabs`]: the open questions of the hub, each line its specification first, with the kind of its semantic problem, by who answers and by a text: those of each product, then of its glossary; their problems, each where it is, its rule, and its message; or the log, live, over an interval and at the levels picked, with Copy; a line opens the page of its item, or the glossary at its term, [UC-11-1], [UC-11-2], [UC-11-3], [UC-11-4], [UC-11-1a1], [UC-12-1], [UC-12-2], [UC-12-2a1]; shows [`OpenQuestion`].(kind, who, question), [`Problem`].(place, rule, message), [`LogLine`].(time, level, message)
- [`Window/ContextMenu`]: the menu of a right click on an open question: Copy, its question, or Copy All Shown, every one that the filters leave, with how many they are, as text to paste to an agent, [UC-11-4a1], [UC-11-4a2]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-11-1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-2]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-3]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-4]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-1a1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-4a1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-4a2]: ../../../../contexts/panel/uc/UC-11.md
[UC-12-1]: ../../../../contexts/panel/uc/UC-12.md
[UC-12-2]: ../../../../contexts/panel/uc/UC-12.md
[UC-12-2a1]: ../../../../contexts/panel/uc/UC-12.md
[`Window/Item`]: Item.md
[`Window/Glossary`]: Glossary.md
[`OpenQuestion`]: ../../../../contexts/hub/model/OpenQuestion.md
[`Problem`]: ../../../../contexts/hub/model/Problem.md
[`LogLine`]: ../../../../contexts/panel/model/LogLine.md
