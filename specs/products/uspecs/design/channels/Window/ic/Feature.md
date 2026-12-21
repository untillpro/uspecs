# Feature

The page of a Feature, a file of Scenarios, where the analyst reads them in the order of the file: its kind, its Context, and its file; its name and its star; then each Scenario, its name, its status, and how far it is implemented, what it verifies, the paths and the requirements that its tags name, each a chip that opens it, and its steps.

- upstreams: [Maxim]
- status: approved
- supports: [UC-4-2]
- leads_to: [`Window/Item`]

## Drawing

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="Place an order" closed="Library; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | v | 1/0; 2 | > | Goals and non-goals | | 2; 2 | v | Contexts | | 24; 3 | CTX | sales | | 14 | v; 4 | > | Model | | 6; 4 | > | Use cases | | 2; 4 | v | Verification | | 6; 5 | FT | Place an order | | 4 | v; 6 | SC | SC-1 | A guest places an order | approved implemented; 6 | SC | SC-2 | An article sells out while the guest orders | approved verified; 6 | SC | SC-3 | The guest changes the order | approved implemented; 6 | SC | SC-4 | The kitchen does not take the order | approved open; 5 | FT | Pay the order | | 2 | >; 3 | CTX | payment | | 10 | >; 2 | > | Design | | 6; 0 | section | Library | | 0; 0 | section | Deliverables | | 1; 0 | section | Projects | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; FT | Place an order" active="Place an order" crumbs="shop; Contexts; sales; Verification; Place an order"></win-editor-tabs>
  <win-item-header kind="FT" kind-name="Feature" place="CTX | sales" file="contexts/sales/verification/UC-1.feature" name="Place an order"></win-item-header>
  <win-scenarios-heading count="4"></win-scenarios-heading>
  <win-scenario item="SC-1" name="A guest places an order" status="approved" progress="implemented" verifies="PTH | UC-1-main | The main path of UC-1 Place an order; R | UC-1-R1 | One kitchen per order" steps="Given the guest has the menu of Harbour Bistro open; When the guest adds 1 Tomato Soup and confirms the order; Then the kitchen of Harbour Bistro has the order; And no other kitchen has it"></win-scenario>
  <win-scenario item="SC-2" name="An article sells out while the guest orders" status="approved" progress="verified" verifies="PTH | UC-1-1a | An article is sold out" steps="Given the Tomato Soup is sold out; When the guest opens the menu; Then the Tomato Soup shows as sold out, and cannot be added"></win-scenario>
  <win-scenario item="SC-3" name="The guest changes the order" status="approved" progress="implemented" verifies="PTH | UC-1-2a | The guest changes the order" steps="Given an order with 1 Tomato Soup, not confirmed; When the guest adds 1 Cheesecake; Then the order has both, and is still open"></win-scenario>
  <win-scenario item="SC-4" name="The kitchen does not take the order" status="approved" progress="open" verifies="PTH | UC-1-3a | The kitchen does not take the order; | UC-1-R9 |" steps="Given the kitchen cannot be reached; When the guest confirms the order; Then the guest sees that the order is not sent"></win-scenario>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open at the Feature, its row selected, with its Scenarios under it
- [`Window/EditorTabs`]: the tab of the Feature, by its name, and its breadcrumbs, [UC-4-2]
- [`Window/ItemHeader`]: names the Feature, its Context, and its file, and stars it, [UC-4-2]
- [`Window/ScenariosHeading`]: the heading of its Scenarios, with their count, [UC-4-2]
- [`Window/Scenario`]: a Scenario of the Feature, its chip opening its page, with its status and how far it is implemented; what it verifies, a chip per path and requirement that its tags name, a click opening its page, and a tag that names no item as written, as `UC-1-R9` of [SC-4]; and its steps, [UC-4-2]; shows [`Item`].(status, progress, links)

[Maxim]: ../../../../origins/Maxim.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[`Window/Item`]: Item.md
[SC-4]: ../../../../contexts/hub/verification/UC-2.feature
[`Item`]: ../../../../contexts/hub/model/Item.md
