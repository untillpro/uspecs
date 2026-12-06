# Glossary

The page of the glossary of a specification in a tab of the editor, where the analyst looks a term up: its terms by section, Product and then each context, each section under a heading that stands out and collapses, each term with its entry, and a search over them, which narrows them to those whose name or entry holds a text, as the analyst types, so that a term is found on the page at once.

- upstreams:
  - [Maxim]
- status: proposed
- supports: [UC-19-1], [UC-19-2], [UC-19-3], [UC-19-4], [UC-19-2a1], [UC-19-4a1], [UC-19-4b1]
- leads_to: [`Window/Item`]

## Drawing

### All terms

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | GL | Glossary | | 6; 0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | // TODO(Maxim): is a course a group of articles or a moment of the meal?; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}"></win-glossary>
</win-frame>
```

### Collapsed

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | GL | Glossary | | 6; 0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary collapsed="ordering" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | // TODO(Maxim): is a course a group of articles or a moment of the meal?; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}"></win-glossary>
</win-frame>
```

### Searched

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | GL | Glossary | | 6; 0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary search="bill" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | // TODO(Maxim): is a course a group of articles or a moment of the meal?; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}"></win-glossary>
</win-frame>
```

### None

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Glossary" rows="0 | GL | Glossary | | 6; 0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; GL | Glossary" active="Glossary" crumbs="shop; Glossary"></win-editor-tabs>
  <win-item-header kind="GL" kind-name="Glossary" product="shop" file="glossary.md:1" name="Glossary" description="The important terms of shop that its model does not define, by the context they belong to."></win-item-header>
  <win-glossary search="voucher" terms="Product | Location | A place of the restaurant that takes orders, with its own menu and kitchen, PRD 1.0; ordering | Open tab | The order of a table that stays open until its bill is paid {BR-2}; ordering | Course | // TODO(Maxim): is a course a group of articles or a moment of the meal?; payment | Tip | An amount that the guest adds to the bill for the staff, PRD 1.0; payment | Refund | {Refund}; payment | Settlement | The end of a bill, once its payments cover it {BR-10}"></win-glossary>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty, as the glossary has a search of its own
- [`Window/SpecTree`]: the tree, its row Glossary first, right under the product and before its collections, as it is read first, selected, [UC-19-1]
- [`Window/EditorTabs`]: the tab of the glossary, and its breadcrumbs, [UC-19-2]
- [`Window/ItemHeader`]: names the glossary and its file, with what it holds
- [`Window/GlossaryTerms`]: the terms by section, Product and then each context, each section under its heading, which stands out and stays at the top of the page as its terms scroll, with its kind tile and its count; a click on a heading collapses or expands its section, and Collapse all and Expand all every section; each term its name standing out over its entry, and its open question, if any; its search narrows them to those whose name or entry holds the text, as the analyst types, marks the text in each, and counts them, opens the sections that hold one and hides the others, None when no term holds it, and Esc or its × clears it, the sections collapsed before it collapsed again; a link in an entry opens its page, [UC-19-2], [UC-19-3], [UC-19-4], [UC-19-2a1], [UC-19-4a1], [UC-19-4b1]; shows [`Term`].(section, name, entry, todo)

[Maxim]: ../../../../origins/Maxim.md
[UC-19-1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-2]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-3]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-4]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-2a1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-4a1]: ../../../../contexts/browse/uc/UC-19.md
[UC-19-4b1]: ../../../../contexts/browse/uc/UC-19.md
[`Window/Item`]: Item.md
[`Term`]: ../../../../contexts/hub/model/Term.md
