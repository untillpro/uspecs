# Item

The page of an item in a tab of the editor, where the analyst reads it: its kind, its context, and its product, its ID and its name, its status, and its star; its description and its fields, and its body, the text, the lists, the tables, and the code after them; then what its kind holds, the paths and the steps of a use case, the fields of an entity, the rows of a lookup, the drawing and the parts of an interaction context, or the drawing of a component, alone, in each place that a drawing gives it; the requirements of a use case, the rules of an element, and the grants of an access rule, each a card under its heading, with its status, where it applies, its fields, and its body; and its links. A tab is closed by its ×, and Back and Forward go through the pages seen.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-4-2], [UC-6-1], [UC-6-2], [UC-8-1], [UC-8-2], [UC-9-1], [UC-9-2]
- leads_to: [`Window/Collection`], [`Window/Product`], [`Window/Anatomy`], [`Window/Glossary`]

## Drawing

### A use case

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | > | Model | | 6; 2 | v | Use cases | | 2; 3 | UC | UC-1 | Place an order | approved; 3 | UC | UC-2 | Pay the order | proposed; 1 | > | payment | | 10; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-1; E | Order | preview" active="UC-1" crumbs="shop; Contexts; sales; Use cases; UC-1"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | sales" product="shop" file="contexts/sales/uc/UC-1.md:1" item="UC-1" name="Place an order" status="approved" starred description="A guest orders from the menu of a location, and the order goes to its kitchen." fields="actor | {Guest}; channels | {Web}; upstreams | {G-1}"></win-item-header>
  <win-use-case-path path="main" steps="1 | Guest adds articles of the menu to the order | Web/Menu; 2 | Guest confirms the order | Web/Checkout; 3 | System sends the order to the kitchen of the location |"></win-use-case-path>
  <win-requirement-card heading="Requirements" count="1" item="UC-1-R1" name="One kitchen per order" status="approved" at="step {3}" text="An order goes to the kitchen of its location, and to no other." fields="upstreams | {G-1}, part: Kitchens; applies in | {Market} North" blocks="p | The kitchen gets:; ul | the lines of the order, each with its quantity | the notes of the guest, if any"></win-requirement-card>
  <win-trace-links links="| G | G-1 | Sell online | yes; sales | E | Order | Order | ; sales | SC | SC-1 | A guest places an order | "></win-trace-links>
</win-frame>
```

### An entity

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Order" rows="0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | v | Model | | 6; 3 | E | Order | | approved; 3 | E | OrderLine | | approved; 3 | VO | Money | | approved; 2 | > | Use cases | | 2; 1 | > | payment | | 10"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-1; E | Order" active="Order" crumbs="shop; Contexts; sales; Model; Order"></win-editor-tabs>
  <win-item-header kind="E" kind-name="Entity" place="CTX | sales" product="shop" file="contexts/sales/model/Order.md:1" item="Order" status="approved" description="An order of a guest, from the menu of one location." fields="owner | {Location}"></win-item-header>
  <win-fields-table identity fields="number | int | its number, within its location; lines | [E] OrderLine | one or more; total | [VO] Money | the sum of its lines; state | one of Open, Sent, Paid | "></win-fields-table>
  <win-requirement-card heading="Rules" count="1" item="Order-BR-1" kind="BR" name="Never empty" status="proposed" text="An order holds one line at least." fields="upstreams | {G-1}"></win-requirement-card>
  <win-trace-links links="sales | UC | UC-1 | Place an order | ; payment | UC | UC-2 | Pay the order | "></win-trace-links>
</win-frame>
```

### An access rule

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="AR-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; AR | AR-1" active="AR-1" crumbs="shop; Rules and requirements; AR-1"></win-editor-tabs>
  <win-item-header kind="AR" kind-name="Access rule" product="shop" file="normative/AR-1.md:1" item="AR-1" name="Staff and orders" status="approved" description="What the staff of a location may do with its orders."></win-item-header>
  <win-requirement-card heading="Grants" count="2" item="AR-1-1" kind="GR" name="Waiters see and change orders" status="approved" fields="actors | {Waiter}; entities | {Order}; operations | see, change"></win-requirement-card>
  <win-requirement-card item="AR-1-2" kind="GR" name="Managers delete orders" status="approved" text="Only an order that is not paid yet." fields="actors | {Manager}; entities | {Order}; operations | see, change, delete"></win-requirement-card>
  <win-trace-links links="| G | G-1 | Sell online | yes"></win-trace-links>
</win-frame>
```

### A requirement with a body

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="R-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; R | R-1" active="R-1" crumbs="shop; Rules and requirements; R-1"></win-editor-tabs>
  <win-item-header kind="R" kind-name="Requirement" product="shop" file="normative/R-1.md:1" item="R-1" name="Pay by card" status="proposed" description="A guest pays an order by card, online or at the counter." fields="upstreams | {G-1}"></win-item-header>
  <win-item-body blocks="p | The cards that the shop takes, by where the order is paid:; table | Where it is paid / {Payment}.method | on the web shop / `Card` or `Wallet` | at the counter / `Card`; ul | A card that is declined leaves the order open, see {UC-2} and its Scenarios, [`UC-2.feature`](../../contexts/payment/verification/UC-2.feature) | The [tip](../../glossary.md#tip) goes on the card with the order | The {PaymentProvider} keeps the cards, and the shop none, as [PCI DSS](https://www.pcisecuritystandards.org/) asks; quote | Every card that the provider takes, from the first day (the brief of the shop); code | json | { &quot;method&quot;: &quot;Card&quot;, &quot;amount&quot;: 54.50 }; p | Visa and Mastercard first. // TODO(Maxim): which other cards? Proposed: American Express"></win-item-body>
  <win-trace-links links="| G | G-1 | Sell online | yes; payment | E | Payment | Payment | ; payment | UC | UC-2 | Pay the order | "></win-trace-links>
</win-frame>
```

### An interaction context

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Checkout" rows="0 | v | Design | | 6; 1 | > | Design system | | 2; 1 | v | Channels | | 4; 2 | v | Web | | 4; 3 | v | Interaction contexts | | 2; 4 | IC | Checkout | | proposed; 4 | IC | Menu | | proposed; 3 | SHL | Shell | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-1; IC | Web/Checkout" active="Web/Checkout" crumbs="shop; Design; Channels; Web; Interaction contexts; Web/Checkout"></win-editor-tabs>
  <win-item-header kind="IC" kind-name="Interaction context" place="CH | Web" product="shop" file="design/channels/Web/ic/Checkout.md:1" item="Web/Checkout" status="proposed" description="Where the guest checks the order and pays it." fields="supports | {UC-1-2}; leads to | {Web/Paid}"></win-item-header>
  <win-drawing drawings="Open; Paid" themes="light; dark" zoom="64" map from="design/ds and design/channels/Web/ds, profile Web"></win-drawing>
  <win-parts-table parts="Web/OrderLines | the lines of the order | {UC-1-2} | {Order}.lines; ds/PrimaryButton | pays the order | {UC-1-2} | "></win-parts-table>
</win-frame>
```

### A component

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="OrderLines" rows="0 | v | Design | | 6; 1 | > | Design system | | 2; 1 | v | Channels | | 4; 2 | v | Web | | 4; 3 | v | Design system of Web | | 2; 4 | CMP | OrderLines | Order lines | proposed; 4 | CMP | Tip | Tip | proposed; 3 | > | Interaction contexts | | 2"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; IC | Web/Checkout; CMP | Web/OrderLines" active="Web/OrderLines" crumbs="shop; Design; Channels; Web; Design system of Web; Components; Web/OrderLines"></win-editor-tabs>
  <win-item-header kind="CMP" kind-name="Component" place="CH | Web" product="shop" file="design/channels/Web/ds/components/OrderLines.md:1" item="Web/OrderLines" name="Order lines" status="proposed" description="The lines of an order, each with its quantity, its article, and its price, and its total." fields="tag | web-order-lines; uses | {ds/Button}"></win-item-header>
  <win-drawing drawings="Checkout · Open; Checkout · Paid" themes="light; dark" zoom="100" from="Checkout, Open, places it, from design/ds and design/channels/Web/ds, profile Web"></win-drawing>
  <win-trace-links links="| IC | Web/Checkout | | ; | CMP | ds/Button | Button | "></win-trace-links>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open down to the item, its row selected
- [`Window/EditorTabs`]: the tabs of the pages open, the active one with its ×, the preview one in italics, and the breadcrumbs of the item, [UC-4-2], [UC-8-1], [UC-8-2]
- [`Window/ItemHeader`]: names the item, its kind, its context, and its status, with its description and its fields, and stars it, [UC-4-2], [UC-9-1], [UC-9-2]; shows [`Item`].status
- [`Window/ItemBody`]: the body of the item, right after its fields, under no heading of its own, its links opening their items, its inline links what they name, a term or a section the glossary at it, a Feature or a folder its page, and a page outside the browser, and its open questions marked, [UC-4-2]; shows [`Item`].(body, open_questions)
- [`Window/UseCasePath`]: a path of a use case and its steps, each with the interaction contexts that support it, [UC-4-2]
- [`Window/FieldsTable`]: the fields of an entity, its identity first, [UC-4-2]
- [`Window/RequirementCard`]: a requirement of a use case, a rule of an element, or a grant of an access rule, under its heading, with its status, the steps that cite a requirement, its fields, its upstreams with their parts and where it holds, and its body, [UC-4-2]; shows [`Item`].(status, links, body)
- [`Window/TraceLinks`]: what the item links, and what links it, [UC-4-2]; shows [`Item`].links
- [`Window/Drawing`]: the drawing of an interaction context, in each of its named drawings, themes, and layouts, or of a component, alone, in each of its places, with the buttons of the anatomy and of the navigation map, [UC-4-2]
- [`Window/PartsTable`]: the parts of an interaction context, [UC-4-2]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-6-1]: ../../../../contexts/browse/uc/UC-6.md
[UC-6-2]: ../../../../contexts/browse/uc/UC-6.md
[UC-8-1]: ../../../../contexts/browse/uc/UC-8.md
[UC-8-2]: ../../../../contexts/browse/uc/UC-8.md
[UC-9-1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-2]: ../../../../contexts/worksets/uc/UC-9.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Product`]: Product.md
[`Window/Anatomy`]: Anatomy.md
[`Window/Glossary`]: Glossary.md
[`Item`]: ../../../../contexts/hub/model/Item.md

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-6-1]: ../../../../contexts/browse/uc/UC-6.md
[UC-6-2]: ../../../../contexts/browse/uc/UC-6.md
[UC-8-1]: ../../../../contexts/browse/uc/UC-8.md
[UC-8-2]: ../../../../contexts/browse/uc/UC-8.md
[UC-9-1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-2]: ../../../../contexts/worksets/uc/UC-9.md
[`Window/Collection`]: Collection.md
[`Window/Product`]: Product.md
[`Window/Anatomy`]: Anatomy.md
[`Window/Glossary`]: Glossary.md
[`Item`]: ../../../../contexts/hub/model/Item.md
