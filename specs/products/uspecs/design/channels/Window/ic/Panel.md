# Panel

The panel under the editor, where the analyst goes through the open questions, the format errors, and the code issues of the hub, whatever the tree shows, all of them or those of one specification that its filter names, and reads the log of uspecsui: a tab each, opened from the header of the window.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs, src/log.rs
- status: approved
- supports: [UC-11-1], [UC-11-2], [UC-11-3], [UC-11-4], [UC-11-1a1], [UC-11-1c1], [UC-11-4a1], [UC-11-4a2], [UC-12-1], [UC-12-2], [UC-12-2a1]
- leads_to: [`Window/Item`], [`Window/Glossary`]

## Drawing

### Open questions

```html
<win-frame hub="shop" questions="3" problems="1" issues="2" panel="Open questions" stats="42 items · 1 format error · 3 open questions · 2 code issues · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-2" rows="0 | v | Contexts | | 24; 1 | v | payment | | 10; 2 | v | Use cases | | 1; 3 | UC | UC-2 | Pay the order | proposed; 2 | v | Model | | 2; 3 | E | Payment | | proposed; 3 | E | Refund | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-2" active="UC-2" crumbs="shop; Contexts; payment; Use cases; UC-2"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | payment" product="shop" file="contexts/payment/uc/UC-2.md:1" item="UC-2" name="Pay the order" status="proposed" description="A guest pays an order by card at the checkout."></win-item-header>
  <win-panel tab="Open questions" lines="shop | Q-3 | [UC] UC-2 | high | gap | Maxim | Which cards does the shop take?; shop | Q-5 | [GL] Course | medium | ambiguity | Maxim | Is a course a group of articles or a moment of the meal?; shop | Q-7 | [E] Refund | low | vagueness | Maxim | How soon is a refund paid?"></win-panel>
</win-frame>
```

### An open question, right-clicked

```html
<win-frame hub="shop" questions="3" problems="1" issues="2" panel="Open questions" stats="42 items · 1 format error · 3 open questions · 2 code issues · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-2" rows="0 | v | Contexts | | 24; 1 | v | payment | | 10; 2 | v | Use cases | | 1; 3 | UC | UC-2 | Pay the order | proposed; 2 | v | Model | | 2; 3 | E | Payment | | proposed; 3 | E | Refund | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-2" active="UC-2" crumbs="shop; Contexts; payment; Use cases; UC-2"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | payment" product="shop" file="contexts/payment/uc/UC-2.md:1" item="UC-2" name="Pay the order" status="proposed" description="A guest pays an order by card at the checkout."></win-item-header>
  <win-panel tab="Open questions" lines="shop | Q-3 | [UC] UC-2 | high | gap | Maxim | Which cards does the shop take?; shop | Q-5 | [GL] Course | medium | ambiguity | Maxim | Is a course a group of articles or a moment of the meal?; shop | Q-7 | [E] Refund | low | vagueness | Maxim | How soon is a refund paid?"></win-panel>
  <win-context-menu items="Copy; Copy All Shown (3)"></win-context-menu>
</win-frame>
```

### Format errors

```html
<win-frame hub="shop" questions="3" problems="1" issues="2" panel="Format errors" stats="42 items · 1 format error · 3 open questions · 2 code issues · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-1" rows="0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | v | Use cases | | 2; 3 | UC | UC-1 | Place an order | approved; 3 | UC | UC-3 | Change an order | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-3" active="UC-3" crumbs="shop; Contexts; sales; Use cases; UC-3"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | sales" product="shop" file="contexts/sales/uc/UC-3.md:1" item="UC-3" name="Change an order" status="proposed" description="A guest changes an order before the kitchen starts it."></win-item-header>
  <win-panel tab="Format errors" lines="contexts/sales/uc/UC-3.md:15 | BR-9 | a step names Waiter, who is no actor of the use case"></win-panel>
</win-frame>
```

### Code issues

```html
<win-frame hub="shop" questions="3" problems="1" issues="2" panel="Code issues" stats="42 items · 1 format error · 3 open questions · 2 code issues · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" rows="0 | section | Projects | | 1; 1 | rv | shop | | 1; 2 | PRJ | ordering-backend | | 2"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | ordering-backend" active="ordering-backend" crumbs="Projects; shop; ordering-backend"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/ordering-backend/_index.md:1" item="ordering-backend" description="The server of the orders of the shop."></win-item-header>
  <win-panel tab="Code issues" lines="ordering-backend | I-2 | high | A refund is paid twice when the provider times out | PaymentsTeam | A guest gets their money back twice | Make the refund idempotent by its ID; ordering-backend | I-1 | medium | The receipt is built in the request | PaymentsTeam | A slow printer holds the checkout | Build it in a job"></win-panel>
</win-frame>
```

### Output

```html
<win-frame hub="shop" questions="1" problems="0" issues="2" panel="Output" stats="42 items · 0 format errors · 1 open question · 2 code issues · 31 files, 31 read in 12 ms">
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
- [`Window/PanelTabs`]: the open questions of the hub, but the decisions, high first, by who answers and by a text: each line its specification, Where, then its ID, what holds it, its severity in the colour of its alert, and the kind of its semantic problem, within a severity by their specification in the order of the tree, then by the number of their ID; their format errors, each where it is, its rule, and its message; the code issues of the projects, high first, each its project, Where, then its ID, its severity in the colour of its alert, what is wrong, who fixes it, what it leads to, and what fixes it; or the log, live, over an interval and at the levels picked, with Copy; a line opens the page of its item, or the glossary at its term, [UC-11-1], [UC-11-2], [UC-11-3], [UC-11-4], [UC-11-1a1], [UC-11-1c1], [UC-12-1], [UC-12-2], [UC-12-2a1]; shows [`OpenQuestion`].(id, severity, kind, owner, question), [`FormatError`].(place, rule, message), [`Issue`].(id, severity, name, owner, consequence, fix), [`LogLine`].(time, level, message)
- [`Window/ContextMenu`]: the menu of a right click on an open question: Copy, its question, or Copy All Shown, every one that the filters leave, with how many they are, as text to paste to an agent, [UC-11-4a1], [UC-11-4a2]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-11-1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-2]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-3]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-4]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-1a1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-1c1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-4a1]: ../../../../contexts/panel/uc/UC-11.md
[UC-11-4a2]: ../../../../contexts/panel/uc/UC-11.md
[UC-12-1]: ../../../../contexts/panel/uc/UC-12.md
[UC-12-2]: ../../../../contexts/panel/uc/UC-12.md
[UC-12-2a1]: ../../../../contexts/panel/uc/UC-12.md
[`Window/Item`]: Item.md
[`Window/Glossary`]: Glossary.md
[`OpenQuestion`]: ../../../../contexts/hub/model/OpenQuestion.md
[`FormatError`]: ../../../../contexts/hub/model/FormatError.md
[`Issue`]: ../../../../contexts/hub/model/Issue.md
[`LogLine`]: ../../../../contexts/panel/model/LogLine.md
