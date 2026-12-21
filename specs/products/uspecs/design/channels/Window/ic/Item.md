# Item

The page of an item in a tab of the editor, where the analyst reads it: its kind, its context, and its product, its ID and its name, its status, and its star; its description and its fields, and its body, the text, the lists, the tables, and the code after them, under no heading of its own; then its sections, each under a rule, its heading in capitals and its count, folded by a click on its head: what its kind holds, the fields and the rules of an element, the rows of a lookup, the drawing and the parts of an interaction context, or the drawing of a component, alone, in each place that a drawing gives it, or the grants of an access rule, each rule or grant a card with its status, its fields, and its body; the use cases of a goal, the section that its page is about, or the Scenarios of a use case, each with how far it is implemented, as its head says after its status; what it contradicts in its sources, as it states, and as a sign after its status says; the steps of a Scenario, with what it verifies under its head; then its links, what links it, its open questions, and its format errors; and over them, on a page of two sections or more, a bar of them, each with its count, which stays over the page as it scrolls, the section in view marked, and a click going to it, and the icon Collapse all at its end, which folds every section. The page of a use case has its conditions and its paths first among its sections: Conditions, its precondition and its guarantees; Paths, the section it is about, under a thick rule, its main path, a card, the extensions that start at a step as chips under it, a click going to one, then the extensions, a card each, its rail by how it ends, folded by a click on its head, and the icon Collapse extensions, at the right end of the head of Paths, folding them all; then its requirements, a card each, with where it applies. A tab is closed by its ×, and Back and Forward go through the pages seen.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-4-2], [UC-6-1], [UC-6-2], [UC-8-1], [UC-8-2], [UC-9-1], [UC-9-2], [UC-20-2], [UC-20-4], [UC-20-6], [UC-20-4a1], [UC-20-4b1], [UC-20-4c1]
- leads_to: [`Window/Collection`], [`Window/Feature`], [`Window/Product`], [`Window/Anatomy`], [`Window/Glossary`]

## Drawing

### A use case

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="UC-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | > | Model | | 6; 2 | v | Use cases | | 2; 3 | UC | UC-1 | Place an order | approved partly; 3 | UC | UC-2 | Pay the order | proposed; 1 | > | payment | | 10; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-1; E | Order | preview" active="UC-1" crumbs="shop; Contexts; sales; Use cases; UC-1"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | sales" product="shop" file="contexts/sales/uc/UC-1.md:1" item="UC-1" name="Place an order" status="approved" progress="partly" progress-count="3 of 4 Scenarios implemented" starred description="A guest orders from the menu of a location, and the order goes to its kitchen." fields="Upstreams | {G-1}; Primary actor | {Guest}; Channels | {Web}"></win-item-header>
  <win-page-sections sections="Conditions | 3; Paths | 5; Requirements | 1; Scenarios | 4; Upstream | 1; Names | 4; Named by | 2; Open questions | 1" emphasis="Paths"></win-page-sections>
  <win-page-section heading="Conditions" count="3">
    <win-uc-conditions rows="Precondition | The {Guest} has the menu of a location open; Success guarantee | The kitchen of the location has the {Order}; Minimal guarantee | No {Order} goes to a kitchen before the guest confirms it"></win-uc-conditions>
  </win-page-section>
  <win-page-section heading="Paths" count="5" emphasis action="Collapse extensions">
    <win-uc-path main path="main" ending="success" progress="implemented" progress-tip="SC-1 A guest places an order: implemented" branches="1 | 1a | back | 1 | An article is sold out; 2 | 2a | back | 1 | The guest changes the order; 3 | 3a | fail | | The kitchen does not take the order; * | *a | fail | | The guest leaves the page" steps="1 | {Guest} adds articles of the menu to the {Order} | Web/Menu | new {Order} `Open`; 2 | {Guest} confirms the {Order} | Web/Checkout | ; 3 | System sends the {Order} to the kitchen of the location ({UC-1-R1}) | | {Order} `Sent`"></win-uc-path>
    <win-uc-subhead heading="Extensions" count="4" hint="each at the step where it starts, by how it ends"></win-uc-subhead>
    <win-uc-path path="1a" at="1" progress="verified" progress-tip="SC-2 An article sells out while the guest orders: verified" condition="An article is sold out" ending="back" back-to="1" steps="1 | System shows the article as sold out, and leaves it out of the {Order} | Web/Menu | "></win-uc-path>
    <win-uc-path path="2a" at="2" progress="implemented" progress-tip="SC-3 The guest changes the order: implemented" condition="The guest changes the order" ending="back" back-to="1" steps="1 | System keeps the {Order} as it is, open | Web/Checkout | "></win-uc-path>
    <win-uc-path path="3a" at="3" progress="open" progress-tip="SC-4 The kitchen does not take the order: not implemented" condition="The kitchen does not take the order" upstreams="{G-1}" ending="fail" steps="1 | System tells the {Guest} that the order is not sent | Web/Checkout | {Order} `Open`" questions="question | Q-2 | medium | gap | {Maxim} | may the guest send the order again, or call the staff? | step 3a1, &quot;System tells the Guest that the order is not sent&quot; | nothing says what the guest does next, and the order stays open | | the guest sends it again, twice at most"></win-uc-path>
    <win-uc-path path="*a" at="*" condition="The guest leaves the page" ending="fail" collapsed steps="1 | System keeps the {Order} `Open` for the next visit | | "></win-uc-path>
  </win-page-section>
  <win-page-section heading="Requirements" count="1">
    <win-requirement-card item="UC-1-R1" name="One kitchen per order" status="approved" at="step {3}" text="An order goes to the kitchen of its location, and to no other." fields="upstreams | {G-1}, part: Kitchens; applies in | {Market} North" blocks="p | The kitchen gets:; ul | the lines of the order, each with its quantity | the notes of the guest, if any"></win-requirement-card>
  </win-page-section>
  <win-page-section heading="Scenarios" count="4">
    <win-progress-list rows="0 | check | implemented | [SC] SC-1 | A guest places an order | implemented | | main, R1; 0 | check | verified | [SC] SC-2 | An article sells out while the guest orders | verified | | 1a; 0 | check | implemented | [SC] SC-3 | The guest changes the order | implemented | | 2a; 0 | check | open | [SC] SC-4 | The kitchen does not take the order | not implemented | | 3a; 0 | check aside | none | | The guest leaves the page | no Scenario | | *a"></win-progress-list>
  </win-page-section>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 ~partly | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="4">
    <win-trace-links heading="Names" links="| CH | Web | Web; | RL | Guest | Guest; | VAR | Market | Market; sales | E | Order | Order"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Named by" count="2">
    <win-item-table heading="Named by" head="Context | ID | Name | Steps" rows="| [IC] Web/Menu | | 1; | [IC] Web/Checkout | | 2"></win-item-table>
  </win-page-section>
  <win-page-section heading="Open questions" count="1">
    <win-item-table heading="Open questions" head="Path | ID | Severity | Question" rows="[PTH] UC-1-3a | Q-2 | medium | {Maxim}: may the guest send the order again, or call the staff?"></win-item-table>
  </win-page-section>
</win-frame>
```

### A goal

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="G-1" rows="0 | v | Goals and non-goals | | 2; 1 | G | G-1 | Sell online | approved partly; 1 | NG | NG-1 | No marketplace | approved; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; G | G-1" active="G-1" crumbs="shop; Goals and non-goals; G-1"></win-editor-tabs>
  <win-item-header kind="G" kind-name="Goal" product="shop" file="goals/G-1.md:1" item="G-1" name="Sell online" status="approved" progress="partly" progress-count="2 of 5 use cases implemented" description="Guests order from the menu of a location and pay without calling it."></win-item-header>
  <win-page-sections sections="Use cases | 5; Downstream | 2" emphasis="Use cases"></win-page-sections>
  <win-page-section heading="Use cases" count="5" emphasis>
    <win-progress-list summary="5 | 1 | 1 | 1 | 0 | 2" open="UC-1" rows="0 | use-case | partly | [UC] UC-1 | Place an order | 1 verified · 1 path without a Scenario | 3 of 4 Scenarios; 1 | check | implemented | [SC] SC-1 | A guest places an order | implemented | | main, R1; 1 | check | verified | [SC] SC-2 | An article sells out while the guest orders | verified | | 1a; 1 | check | implemented | [SC] SC-3 | The guest changes the order | implemented | | 2a; 1 | check | open | [SC] SC-4 | The kitchen does not take the order | not implemented | | 3a; 1 | check aside | none | | The guest leaves the page | no Scenario | | *a; 0 | use-case | none | [UC] UC-2 | Pay the order | proposed | no Scenarios; 0 | use-case | none | [UC] UC-3 | Change an order | proposed | no Scenarios; 0 | use-case | implemented | [UC] UC-4 | Refund an order | 1 verified | 2 of 2 Scenarios; 1 | check | verified | [SC] SC-5 | A manager refunds an order | verified | | main; 1 | check | implemented | [SC] SC-6 | The provider refuses the refund | implemented | | 2a; 0 | use-case | verified | [UC] UC-5 | Save a card | | 1 of 1 Scenario; 1 | check | verified | [SC] SC-7 | A guest saves a card while paying | verified | | main"></win-progress-list>
  </win-page-section>
  <win-page-section heading="Downstream" count="2">
    <win-item-table heading="Downstream" head="Context | ID | Name | Steps" rows="| [AR] AR-1 | Staff and orders | ; | [R] R-1 | Pay by card | "></win-item-table>
  </win-page-section>
</win-frame>
```

### A Scenario

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="SC-1" closed="Library; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | v | 1/0; 2 | > | Goals and non-goals | | 2; 2 | v | Contexts | | 24; 3 | CTX | sales | | 14 | v; 4 | > | Model | | 6; 4 | > | Use cases | | 2; 4 | v | Verification | | 6; 5 | FT | Place an order | | 4 | v; 6 | SC | SC-1 | A guest places an order | approved implemented; 6 | SC | SC-2 | An article sells out while the guest orders | approved verified; 6 | SC | SC-3 | The guest changes the order | approved implemented; 6 | SC | SC-4 | The kitchen does not take the order | approved open; 5 | FT | Pay the order | | 2 | >; 3 | CTX | payment | | 10 | >; 2 | > | Design | | 6; 0 | section | Library | | 0; 0 | section | Deliverables | | 1; 0 | section | Projects | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; FT | Place an order; SC | SC-1" active="SC-1" crumbs="shop; Contexts; sales; Verification; Place an order; SC-1"></win-editor-tabs>
  <win-item-header kind="SC" kind-name="Scenario" place="FT | UC-1.feature" product="shop" file="contexts/sales/verification/UC-1.feature:4" item="SC-1" name="A guest places an order" status="approved" progress="implemented" progress-count="implemented"></win-item-header>
  <win-scenario-verifies verifies="PTH | UC-1-main | The main path of UC-1 Place an order; R | UC-1-R1 | One kitchen per order"></win-scenario-verifies>
  <win-page-sections sections="Steps | 4; Upstream | 2"></win-page-sections>
  <win-page-section heading="Steps" count="4">
    <win-scenario-steps steps="Given the guest has the menu of Harbour Bistro open; When the guest adds 1 Tomato Soup and confirms the order; Then the kitchen of Harbour Bistro has the order; And no other kitchen has it"></win-scenario-steps>
  </win-page-section>
  <win-page-section heading="Upstream" count="2">
    <win-item-table heading="Upstream" head="Context | ID | Name" rows="sales | [R] UC-1-R1 | One kitchen per order; sales | [PTH] UC-1-main | "></win-item-table>
  </win-page-section>
</win-frame>
```

### An entity

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Order" rows="0 | v | Contexts | | 24; 1 | v | sales | | 14; 2 | v | Model | | 6; 3 | E | Order | | approved; 3 | E | OrderLine | | approved; 3 | VO | Money | | approved; 2 | > | Use cases | | 2; 1 | > | payment | | 10"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-1; E | Order" active="Order" crumbs="shop; Contexts; sales; Model; Order"></win-editor-tabs>
  <win-item-header kind="E" kind-name="Entity" place="CTX | sales" product="shop" file="contexts/sales/model/Order.md:1" item="Order" status="approved" description="An order of a guest, from the menu of one location." fields="owner | {Location}"></win-item-header>
  <win-page-sections sections="Fields | 4; Rules | 1; Upstream | 1; Names | 3; Named by | 2"></win-page-sections>
  <win-page-section heading="Fields" count="4">
    <win-fields-table identity fields="number | int | its number, within its location; lines | [E] OrderLine | one or more; total | [VO] Money | the sum of its lines; state | one of Open, Sent, Paid | "></win-fields-table>
  </win-page-section>
  <win-page-section heading="Rules" count="1">
    <win-requirement-card item="Order-BR-1" kind="BR" name="Never empty" status="proposed" text="An order holds one line at least." fields="upstreams | {G-1}"></win-requirement-card>
  </win-page-section>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="3">
    <win-trace-links heading="Names" links="sales | E | Location | Location; sales | VO | Money | Money; sales | E | OrderLine | OrderLine"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Named by" count="2">
    <win-item-table heading="Named by" head="Context | ID | Name | Steps" rows="sales | [UC] UC-1 | Place an order | 1, 3; payment | [UC] UC-2 | Pay the order | "></win-item-table>
  </win-page-section>
</win-frame>
```

### An access rule

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="AR-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; AR | AR-1" active="AR-1" crumbs="shop; Rules and requirements; AR-1"></win-editor-tabs>
  <win-item-header kind="AR" kind-name="Access rule" product="shop" file="normative/AR-1.md:1" item="AR-1" name="Staff and orders" status="approved" description="What the staff of a location may do with its orders."></win-item-header>
  <win-page-sections sections="Entity grants | 2; Upstream | 1; Names | 3"></win-page-sections>
  <win-page-section heading="Entity grants" count="2">
    <win-requirement-card item="AR-1-1" kind="GR" name="Waiters see and change orders" status="approved" fields="actors | {Waiter}; entities | {Order}; operations | see, change"></win-requirement-card>
    <win-requirement-card item="AR-1-2" kind="GR" name="Managers delete orders" status="approved" text="Only an order that is not paid yet." fields="actors | {Manager}; entities | {Order}; operations | see, change, delete"></win-requirement-card>
  </win-page-section>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="3">
    <win-trace-links heading="Names" links="| RL | Manager | Manager; | RL | Waiter | Waiter; sales | E | Order | Order"></win-trace-links>
  </win-page-section>
</win-frame>
```

### A requirement that contradicts its source

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="R-2" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 1 | R | R-2 | A QR code expires | approved contradicts; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; R | R-2" active="R-2" crumbs="shop; Rules and requirements; R-2"></win-editor-tabs>
  <win-item-header kind="R" kind-name="Requirement" product="shop" file="normative/R-2.md:1" item="R-2" name="A QR code expires" status="approved" contradicts="PRD R-QR-9" description="The QR code of a table expires after 12 hours."></win-item-header>
  <win-page-sections sections="Contradictions | 1; Upstream | 1"></win-page-sections>
  <win-page-section heading="Contradictions" count="1">
    <win-item-table heading="Contradictions" head="Source | Part | The source says | Why the item departs from it" rows="[ES] PRD | R-QR-9 | R-QR-9 says 24 hours | no table is served for longer than 12"></win-item-table>
  </win-page-section>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| ES | PRD | The PRD of the shop"></win-trace-links>
  </win-page-section>
</win-frame>
```

### A requirement with a body

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="R-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; R | R-1" active="R-1" crumbs="shop; Rules and requirements; R-1"></win-editor-tabs>
  <win-item-header kind="R" kind-name="Requirement" product="shop" file="normative/R-1.md:1" item="R-1" name="Pay by card" status="proposed" description="A guest pays an order by card, online or at the counter." fields="upstreams | {G-1}"></win-item-header>
  <win-item-body blocks="p | The cards that the shop takes, by where the order is paid:; table | Where it is paid / {Payment}.method | on the web shop / `Card` or `Wallet` | at the counter / `Card`; ul | A card that is declined leaves the order open, see {UC-2} and its Scenarios, [`UC-2.feature`](../../contexts/payment/verification/UC-2.feature) | The [tip](../../glossary.md#tip) goes on the card with the order | The {PaymentProvider} keeps the cards, and the shop none, as [PCI DSS](https://www.pcisecuritystandards.org/) asks; quote | Every card that the provider takes, from the first day (the brief of the shop); code | json | { &quot;method&quot;: &quot;Card&quot;, &quot;amount&quot;: 54.50 }; p | Visa and Mastercard first.; question | Q-3 | medium | vagueness | {Maxim} | which cards does the shop take, besides Visa and Mastercard? | &quot;Every card that the provider takes, from the first day&quot; | every card names no card, and the provider adds cards over time | | American Express too; question | Q-4 | high | contradiction | {JaneDoe} | does the tip go on the card of the order? | {R-1}: &quot;The tip goes on the card with the order&quot; / {UC-2}, step 4: &quot;The guest pays the tip apart, in cash or by card&quot; | R-1 puts the tip on the card of the order, and UC-2 lets the guest pay it apart; decision | Q-1 | {Maxim} | 2026-11-30 | does the shop keep the cards of its guests? | no, the provider keeps them, and the shop none"></win-item-body>
  <win-page-sections sections="Upstream | 1; Names | 2; Open questions | 2"></win-page-sections>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="2">
    <win-trace-links heading="Names" links="payment | E | Payment | Payment; payment | UC | UC-2 | Pay the order"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Open questions" count="2">
    <win-item-table heading="Open questions" head="ID | Severity | Question" rows="Q-3 | medium | {Maxim}: which cards does the shop take, besides Visa and Mastercard? Proposed: American Express too; Q-4 | high | {JaneDoe}: does the tip go on the card of the order?"></win-item-table>
  </win-page-section>
</win-frame>
```

### A diagram

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="R-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; R | R-1" active="R-1" crumbs="shop; Rules and requirements; R-1"></win-editor-tabs>
  <win-item-header kind="R" kind-name="Requirement" product="shop" file="normative/R-1.md:1" item="R-1" name="Pay by card" status="proposed" description="A guest pays an order by card, online or at the counter." fields="upstreams | {G-1}"></win-item-header>
  <win-item-body blocks="p | The cards that the shop takes, by where the order is paid:; table | Where it is paid / {Payment}.method | on the web shop / `Card` or `Wallet` | at the counter / `Card`; ul | A card that is declined leaves the order open, see {UC-2} and its Scenarios, [`UC-2.feature`](../../contexts/payment/verification/UC-2.feature) | The [tip](../../glossary.md#tip) goes on the card with the order | The {PaymentProvider} keeps the cards, and the shop none, as [PCI DSS](https://www.pcisecuritystandards.org/) asks; quote | Every card that the provider takes, from the first day (the brief of the shop); code | json | { &quot;method&quot;: &quot;Card&quot;, &quot;amount&quot;: 54.50 }; p | Visa and Mastercard first.; question | Q-3 | medium | vagueness | {Maxim} | which cards does the shop take, besides Visa and Mastercard? | &quot;Every card that the provider takes, from the first day&quot; | every card names no card, and the provider adds cards over time | | American Express too; question | Q-4 | high | contradiction | {JaneDoe} | does the tip go on the card of the order? | {R-1}: &quot;The tip goes on the card with the order&quot; / {UC-2}, step 4: &quot;The guest pays the tip apart, in cash or by card&quot; | R-1 puts the tip on the card of the order, and UC-2 lets the guest pay it apart; decision | Q-1 | {Maxim} | 2026-11-30 | does the shop keep the cards of its guests? | no, the provider keeps them, and the shop none"></win-item-body>
  <win-diagram></win-diagram>
  <win-page-sections sections="Upstream | 1; Names | 2; Open questions | 2"></win-page-sections>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="2">
    <win-trace-links heading="Names" links="payment | E | Payment | Payment; payment | UC | UC-2 | Pay the order"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Open questions" count="2">
    <win-item-table heading="Open questions" head="ID | Severity | Question" rows="Q-3 | medium | {Maxim}: which cards does the shop take, besides Visa and Mastercard? Proposed: American Express too; Q-4 | high | {JaneDoe}: does the tip go on the card of the order?"></win-item-table>
  </win-page-section>
</win-frame>
```

### A diagram, expanded

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="R-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; R | R-1" active="R-1" crumbs="shop; Rules and requirements; R-1"></win-editor-tabs>
  <win-item-header kind="R" kind-name="Requirement" product="shop" file="normative/R-1.md:1" item="R-1" name="Pay by card" status="proposed" description="A guest pays an order by card, online or at the counter." fields="upstreams | {G-1}"></win-item-header>
  <win-item-body blocks="p | The cards that the shop takes, by where the order is paid:; table | Where it is paid / {Payment}.method | on the web shop / `Card` or `Wallet` | at the counter / `Card`; ul | A card that is declined leaves the order open, see {UC-2} and its Scenarios, [`UC-2.feature`](../../contexts/payment/verification/UC-2.feature) | The [tip](../../glossary.md#tip) goes on the card with the order | The {PaymentProvider} keeps the cards, and the shop none, as [PCI DSS](https://www.pcisecuritystandards.org/) asks; quote | Every card that the provider takes, from the first day (the brief of the shop); code | json | { &quot;method&quot;: &quot;Card&quot;, &quot;amount&quot;: 54.50 }; p | Visa and Mastercard first.; question | Q-3 | medium | vagueness | {Maxim} | which cards does the shop take, besides Visa and Mastercard? | &quot;Every card that the provider takes, from the first day&quot; | every card names no card, and the provider adds cards over time | | American Express too; question | Q-4 | high | contradiction | {JaneDoe} | does the tip go on the card of the order? | {R-1}: &quot;The tip goes on the card with the order&quot; / {UC-2}, step 4: &quot;The guest pays the tip apart, in cash or by card&quot; | R-1 puts the tip on the card of the order, and UC-2 lets the guest pay it apart; decision | Q-1 | {Maxim} | 2026-11-30 | does the shop keep the cards of its guests? | no, the provider keeps them, and the shop none"></win-item-body>
  <win-diagram expanded></win-diagram>
  <win-page-sections sections="Upstream | 1; Names | 2; Open questions | 2"></win-page-sections>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="2">
    <win-trace-links heading="Names" links="payment | E | Payment | Payment; payment | UC | UC-2 | Pay the order"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Open questions" count="2">
    <win-item-table heading="Open questions" head="ID | Severity | Question" rows="Q-3 | medium | {Maxim}: which cards does the shop take, besides Visa and Mastercard? Proposed: American Express too; Q-4 | high | {JaneDoe}: does the tip go on the card of the order?"></win-item-table>
  </win-page-section>
</win-frame>
```

### Find in the page

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="R-1" rows="0 | > | Goals and non-goals | | 2; 0 | v | Rules and requirements | | 5; 1 | AR | AR-1 | Staff and orders | approved; 1 | BR | BR-1 | An order goes to one kitchen | approved; 1 | R | R-1 | Pay by card | proposed; 0 | > | Contexts | | 24; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; R | R-1" active="R-1" crumbs="shop; Rules and requirements; R-1"></win-editor-tabs>
  <win-find-bar text="card" current="2"></win-find-bar>
  <win-item-header kind="R" kind-name="Requirement" product="shop" file="normative/R-1.md:1" item="R-1" name="Pay by card" status="proposed" description="A guest pays an order by card, online or at the counter." fields="upstreams | {G-1}"></win-item-header>
  <win-item-body blocks="p | The cards that the shop takes, by where the order is paid:; table | Where it is paid / {Payment}.method | on the web shop / `Card` or `Wallet` | at the counter / `Card`; ul | A card that is declined leaves the order open, see {UC-2} and its Scenarios, [`UC-2.feature`](../../contexts/payment/verification/UC-2.feature) | The [tip](../../glossary.md#tip) goes on the card with the order | The {PaymentProvider} keeps the cards, and the shop none, as [PCI DSS](https://www.pcisecuritystandards.org/) asks; quote | Every card that the provider takes, from the first day (the brief of the shop); code | json | { &quot;method&quot;: &quot;Card&quot;, &quot;amount&quot;: 54.50 }; p | Visa and Mastercard first.; question | Q-3 | medium | vagueness | {Maxim} | which cards does the shop take, besides Visa and Mastercard? | &quot;Every card that the provider takes, from the first day&quot; | every card names no card, and the provider adds cards over time | | American Express too; question | Q-4 | high | contradiction | {JaneDoe} | does the tip go on the card of the order? | {R-1}: &quot;The tip goes on the card with the order&quot; / {UC-2}, step 4: &quot;The guest pays the tip apart, in cash or by card&quot; | R-1 puts the tip on the card of the order, and UC-2 lets the guest pay it apart; decision | Q-1 | {Maxim} | 2026-11-30 | does the shop keep the cards of its guests? | no, the provider keeps them, and the shop none"></win-item-body>
  <win-page-sections sections="Upstream | 1; Names | 2; Open questions | 2"></win-page-sections>
  <win-page-section heading="Upstream" count="1">
    <win-trace-links heading="Upstream" links="| G | G-1 | Sell online"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Names" count="2">
    <win-trace-links heading="Names" links="payment | E | Payment | Payment; payment | UC | UC-2 | Pay the order"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Open questions" count="2">
    <win-item-table heading="Open questions" head="ID | Severity | Question" rows="Q-3 | medium | {Maxim}: which cards does the shop take, besides Visa and Mastercard? Proposed: American Express too; Q-4 | high | {JaneDoe}: does the tip go on the card of the order?"></win-item-table>
  </win-page-section>
</win-frame>
```

### An interaction context

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Checkout" rows="0 | v | Design | | 6; 1 | > | Design system | | 2; 1 | v | Channels | | 4; 2 | v | Web | | 4; 3 | v | Interaction contexts | | 2; 4 | IC | Checkout | | proposed; 4 | IC | Menu | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; UC | UC-1; IC | Web/Checkout" active="Web/Checkout" crumbs="shop; Design; Channels; Web; Interaction contexts; Web/Checkout"></win-editor-tabs>
  <win-item-header kind="IC" kind-name="Interaction context" place="CH | Web" product="shop" file="design/channels/Web/ic/Checkout.md:1" item="Web/Checkout" status="proposed" description="Where the guest checks the order and pays it." fields="supports | {UC-1-2}; leads to | {Web/Paid}"></win-item-header>
  <win-page-sections sections="Drawing | 2; Parts | 2; Names | 2"></win-page-sections>
  <win-page-section heading="Drawing" count="2">
    <win-drawing drawings="Open; Paid" themes="light; dark" zoom="64" map from="design/ds and design/channels/Web/ds, profile Web"></win-drawing>
  </win-page-section>
  <win-page-section heading="Parts" count="2">
    <win-parts-table parts="Web/OrderLines | the lines of the order | {UC-1-2} | {Order}.lines; shop/PrimaryButton | pays the order | {UC-1-2} | "></win-parts-table>
  </win-page-section>
  <win-page-section heading="Names" count="2">
    <win-trace-links heading="Names" links="| IC | Web/Paid |; sales | STP | UC-1-2 | The guest confirms the order"></win-trace-links>
  </win-page-section>
</win-frame>
```

### A component

```html
<win-frame hub="shop" questions="4" problems="0" stats="42 items · 0 problems · 4 open questions · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="OrderLines" rows="0 | v | Design | | 6; 1 | > | Design system | | 2; 1 | v | Channels | | 4; 2 | v | Web | | 4; 3 | v | Design system of Web | | 2; 4 | CMP | OrderLines | Order lines | proposed; 4 | CMP | Tip | Tip | proposed; 3 | > | Interaction contexts | | 2"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; IC | Web/Checkout; CMP | Web/OrderLines" active="Web/OrderLines" crumbs="shop; Design; Channels; Web; Design system of Web; Components; Web/OrderLines"></win-editor-tabs>
  <win-item-header kind="CMP" kind-name="Component" place="CH | Web" product="shop" file="design/channels/Web/ds/components/OrderLines.md:1" item="Web/OrderLines" name="Order lines" status="proposed" description="The lines of an order, each with its quantity, its article, and its price, and its total." fields="tag | web-order-lines; uses | {ds/Button}"></win-item-header>
  <win-page-sections sections="Drawing | 2; Names | 1; Named by | 1"></win-page-sections>
  <win-page-section heading="Drawing" count="2">
    <win-drawing drawings="Checkout · Open; Checkout · Paid" themes="light; dark" zoom="100" from="Checkout, Open, places it, from design/ds and design/channels/Web/ds, profile Web"></win-drawing>
  </win-page-section>
  <win-page-section heading="Names" count="1">
    <win-trace-links heading="Names" links="| CMP | ds/Button | Button"></win-trace-links>
  </win-page-section>
  <win-page-section heading="Named by" count="1">
    <win-item-table heading="Named by" head="Context | ID | Name | Steps" rows="| [IC] Web/Checkout | | "></win-item-table>
  </win-page-section>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open down to the item, its row selected
- [`Window/EditorTabs`]: the tabs of the pages open, the active one with its ×, the preview one in italics, and the breadcrumbs of the item, [UC-4-2], [UC-8-1], [UC-8-2]
- [`Window/FindBar`]: Find in the page, Ctrl+F: its box at the top right of the editor, what it found, `2 of 13`, every match on the page marked and the current one stronger, the one before and the next, by Enter and Shift+Enter or F3 and Shift+F3, unfolding a folded section or path to its match, and Escape closing it, [UC-20-2], [UC-20-4], [UC-20-6], [UC-20-4a1], [UC-20-4b1], [UC-20-4c1]
- [`Window/ItemHeader`]: names the item, its kind, its context, and its status, how far a goal, a use case, a Scenario, or an item that writes it is implemented, its description, and its fields, and stars it: its progress with its count, and the sign of a contradiction with a source, when it states one, [UC-4-2], [UC-9-1], [UC-9-2]; shows [`Item`].(status, progress, contradictions)
- [`Window/ItemBody`]: the body of the item: right after its fields, under no heading of its own, its links opening their items, its inline links what they name, a term or a section the glossary at it, a Feature or a folder its page, and a page outside the browser, and its open questions and its decisions, each a box of its own, [UC-4-2]; shows [`Item`].(body, open_questions)
- [`Window/Diagram`]: a block of Mermaid of a body drawn as its diagram, its tools on a hover, Zoom out, Zoom in, Fit, Expand, and Copy, zoomed and moved in its place, and expanded over the window, fit to it, [UC-4-2]
- [`Window/PageSections`]: the sections of the page of an item of two sections or more: each with its count, over the page as it scrolls, the one in view marked, a click going to it, unfolded, and the icon Collapse all sections, which folds every section to its head, or Expand all sections, which unfolds them, [UC-4-2]
- [`Window/PageSection`]: a section of the page of an item: Fields, Rules, Entity grants, Channel grants, Drawing, Parts, Upstream, Downstream, Names, Named by, or Open questions, and on the page of a use case Conditions, Paths, Requirements, and Scenarios, on that of a goal Use cases, folded by a click on its head, and Paths with the icon Collapse extensions, which folds the extensions, or Expand extensions, which unfolds them, [UC-4-2]
- [`Window/ProgressList`]: the use cases of a goal, or the Scenarios of a use case, each with how far it is implemented: over the use cases, what they come to, each opening to its Scenarios, and each Scenario with the paths and the requirements that it checks, and the paths with none, [UC-4-2]; shows [`Item`].progress
- [`Window/UseCaseConditions`]: the precondition and the guarantees of the use case, [UC-4-2]
- [`Window/UseCasePath`]: a path of the use case: the main one, with the chips of the extensions under the steps where they start, a click going to one, or an extension, folded by a click on its head, each with its steps, the interaction contexts that support them, and their outcomes, then its open questions and its decisions, [UC-4-2]
- [`Window/UseCaseSubhead`]: the heading of the extensions of the use case, with their count, [UC-4-2]
- [`Window/ScenarioVerifies`]: what a Scenario verifies, under its head, a chip per path and requirement that its tags name, a click opening its page, [UC-4-2]; shows [`Item`].links
- [`Window/ScenarioSteps`]: the steps of a Scenario, the section Steps of its page, [UC-4-2]
- [`Window/ItemTable`]: what the item contradicts, what links it, and its open questions: its contradictions with its sources; the items downstream of it and those that only name it, a section each, with the steps that link it; and its open questions, each by its ID and its severity, with its path on the page of a use case, [UC-4-2]; shows [`Item`].(links, contradictions, open_questions)
- [`Window/FieldsTable`]: the fields of an entity, its identity first, [UC-4-2]
- [`Window/RequirementCard`]: a requirement, a rule, or a grant, a card in its section: a requirement of a use case, a rule of an element, an entity grant of an access rule, or a channel grant of a channel, with its status, the steps that cite a requirement, its fields, its upstreams with their parts and where it holds, and its body, [UC-4-2]; shows [`Item`].(status, links, body)
- [`Window/TraceLinks`]: what the item links, its upstreams and the items it names, a section each, [UC-4-2]; shows [`Item`].links
- [`Window/Drawing`]: the drawing of an interaction context or of a component: an interaction context in each of its named drawings, themes, and layouts, or of a component, alone, in each of its places, with the buttons of the anatomy and of the navigation map, in a bar over it, [UC-4-2]
- [`Window/PartsTable`]: the parts of an interaction context, [UC-4-2]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-6-1]: ../../../../contexts/browse/uc/UC-6.md
[UC-6-2]: ../../../../contexts/browse/uc/UC-6.md
[UC-8-1]: ../../../../contexts/browse/uc/UC-8.md
[UC-8-2]: ../../../../contexts/browse/uc/UC-8.md
[UC-9-1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-2]: ../../../../contexts/worksets/uc/UC-9.md
[UC-20-2]: ../../../../contexts/browse/uc/UC-20.md
[UC-20-4]: ../../../../contexts/browse/uc/UC-20.md
[UC-20-6]: ../../../../contexts/browse/uc/UC-20.md
[UC-20-4a1]: ../../../../contexts/browse/uc/UC-20.md
[UC-20-4b1]: ../../../../contexts/browse/uc/UC-20.md
[UC-20-4c1]: ../../../../contexts/browse/uc/UC-20.md
[`Window/Collection`]: Collection.md
[`Window/Feature`]: Feature.md
[`Window/Product`]: Product.md
[`Window/Anatomy`]: Anatomy.md
[`Window/Glossary`]: Glossary.md
[`Item`]: ../../../../contexts/hub/model/Item.md
