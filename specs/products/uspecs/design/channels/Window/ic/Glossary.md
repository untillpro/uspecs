# Glossary

The page of the glossary of a specification in a tab of the editor, where the analyst looks a term up: a table per section, Product and then each context, a term a row, its name in a column of its own and its definition beside it, as the tables of an item page, each section under a heading with a strong line under it, which collapses, its name a link to the page of its context, or to the Product page; and a search over them, which narrows the rows to those whose name or definition holds a text, as the analyst types, so that a term is found on the page at once, in the dark themes as in the light ones.

- upstreams:
  - [Maxim]
- status: approved
- supports: [UC-19-1], [UC-19-2], [UC-19-3], [UC-19-4], [UC-19-1a1], [UC-19-1b1], [UC-19-2a1], [UC-19-2b1], [UC-19-4a1], [UC-19-4b1]
- leads_to: [`Window/Item`], [`Window/Collection`], [`Window/Product`]

## Drawing

### All terms

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary questions="Course | question | Q-5 | medium | ambiguity | {Maxim} | is a course a group of articles, or a moment of the meal? | &quot;The articles of an order that the kitchen sends together, as the menu groups them&quot; | the entry reads two ways: / a group of articles of the menu, such as the starters / a moment of the meal, whatever the menu groups / … | | a moment of the meal; Course | decision | Q-6 | {Maxim} | 2026-11-30 | is a course a term of the product, or of ordering alone? | of ordering alone, as the kitchen has none" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; Product | Menu | The articles that a location sells, by category, each with its price, its options, and its allergens, as the guest browses them in every channel {BR-4}; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | The articles of an order that the kitchen sends together, as the menu groups them; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}; payment | Split bill | Paying a share of a bill, by its lines, by an equal share for each guest, or by an amount, until the payments cover its total {BR-10}, {R-3}"></win-glossary>
</win-frame>
```

### Collapsed

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary questions="Course | question | Q-5 | medium | ambiguity | {Maxim} | is a course a group of articles, or a moment of the meal? | &quot;The articles of an order that the kitchen sends together, as the menu groups them&quot; | the entry reads two ways: / a group of articles of the menu, such as the starters / a moment of the meal, whatever the menu groups / … | | a moment of the meal; Course | decision | Q-6 | {Maxim} | 2026-11-30 | is a course a term of the product, or of ordering alone? | of ordering alone, as the kitchen has none" collapsed="ordering" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; Product | Menu | The articles that a location sells, by category, each with its price, its options, and its allergens, as the guest browses them in every channel {BR-4}; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | The articles of an order that the kitchen sends together, as the menu groups them; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}; payment | Split bill | Paying a share of a bill, by its lines, by an equal share for each guest, or by an amount, until the payments cover its total {BR-10}, {R-3}"></win-glossary>
</win-frame>
```

### Searched

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary questions="Course | question | Q-5 | medium | ambiguity | {Maxim} | is a course a group of articles, or a moment of the meal? | &quot;The articles of an order that the kitchen sends together, as the menu groups them&quot; | the entry reads two ways: / a group of articles of the menu, such as the starters / a moment of the meal, whatever the menu groups / … | | a moment of the meal; Course | decision | Q-6 | {Maxim} | 2026-11-30 | is a course a term of the product, or of ordering alone? | of ordering alone, as the kitchen has none" search="bill" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; Product | Menu | The articles that a location sells, by category, each with its price, its options, and its allergens, as the guest browses them in every channel {BR-4}; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | The articles of an order that the kitchen sends together, as the menu groups them; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}; payment | Split bill | Paying a share of a bill, by its lines, by an equal share for each guest, or by an amount, until the payments cover its total {BR-10}, {R-3}"></win-glossary>
</win-frame>
```

### None

```html
<win-frame hub="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 open question · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary questions="Course | question | Q-5 | medium | ambiguity | {Maxim} | is a course a group of articles, or a moment of the meal? | &quot;The articles of an order that the kitchen sends together, as the menu groups them&quot; | the entry reads two ways: / a group of articles of the menu, such as the starters / a moment of the meal, whatever the menu groups / … | | a moment of the meal; Course | decision | Q-6 | {Maxim} | 2026-11-30 | is a course a term of the product, or of ordering alone? | of ordering alone, as the kitchen has none" search="voucher" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; Product | Menu | The articles that a location sells, by category, each with its price, its options, and its allergens, as the guest browses them in every channel {BR-4}; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | The articles of an order that the kitchen sends together, as the menu groups them; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}; payment | Split bill | Paying a share of a bill, by its lines, by an equal share for each guest, or by an amount, until the payments cover its total {BR-10}, {R-3}"></win-glossary>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty, as the glossary has a search of its own
- [`Window/SpecTree`]: the tree, its row Glossary last, under the product, after its collections, selected, [UC-19-1]
- [`Window/EditorTabs`]: the tab of the glossary, and its breadcrumbs, [UC-19-2]
- [`Window/ItemHeader`]: names the glossary and its file, with what it holds
- [`Window/GlossaryTerms`]: the terms by section: Product and then each context, each section a table, Term and Definition, under its heading, which stays under the search at the top of the page as its rows scroll, with its kind tile and its count; a click on a heading collapses or expands its section, but on its name, a link, which opens the page of its context, or the Product page, as a link does, and one icon every section, Collapse all sections while one shown is open, or Expand all sections while all are collapsed; each term a row, its name in a column of its own and its definition beside it, and its open questions and its decisions, a box each under its definition, the open question marked when the panel or the Product page opened the glossary at it, its section opened and the search cleared; the row of a term marked when an inline link of a page opened the glossary at it, or the heading of a section shown, the section opened and the search cleared; its search narrows the rows to those whose name or definition holds the text, as the analyst types, marks the text in each, and counts them, opens the sections that hold one and hides the others, None when no term holds it, and Esc or its × clears it, the sections collapsed before it collapsed again; a link in a definition opens its page, [UC-19-2], [UC-19-3], [UC-19-4], [UC-19-1a1], [UC-19-1b1], [UC-19-2a1], [UC-19-2b1], [UC-19-4a1], [UC-19-4b1]; shows [`Term`].(section, name, entry, questions)

[Maxim]: ../../../../origins/Maxim.md
[UC-19-1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-2]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-3]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-4]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-1a1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-1b1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-2a1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-2b1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-4a1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-4b1]: ../../../../contexts/browse/uc/UC-19.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Product`]: Product.md
[`Term`]: ../../../../contexts/hub/model/Term.md
