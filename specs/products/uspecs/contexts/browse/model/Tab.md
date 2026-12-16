# Tab

A tab of the editor, which shows a page: the Product page of a product, the page of an item, of a group, of a Feature, or of a glossary, or one of the Library, of a deliverable, or of a project; one strip of tabs for every product of the hub.

- status: approved
- type: Entity
- identity: its page, within the specification open
- fields:
  - page: [`Product`] | [`Item`] | [`Group`] | [`Library`] | [`RuleSet`] | [`Deliverable`] | [`Project`], what it shows; the glossary and a Feature of a product, a kind and a design system of the Library, a rule of a rule set, and the Architecture, the Scope, a component, a subsystem, or a file of a project too
  - scroll: decimal, its scroll position, in pixels of the page
  - active: bool, whether it is the tab shown; one is
  - pinned: bool, whether it is pinned, as in VS Code: a pin in place of its ×, which unpins it, and closed by Close in its menu alone, never by a middle click, Close Others, or Close to the Right
  - mode: [`TabMode`]
- transitions of mode:
  - Preview -> Regular: its page is picked again, or the tab is double-clicked or pinned

A preview tab, its title in italic, is reused by the next pick; a regular tab stays.

## Rules

### Tab-BR-1: One tab per page

No two tabs show the same page: an item is in one tab at most.

- upstreams:
  - [USPECSUI]
    - part: README.md, Tabs
- status: approved

### Tab-BR-2: The last tab stays

One tab at least is open: the last one does not close, so that the editor is never empty.

- upstreams:
  - [USPECSUI]
    - part: README.md, Tabs
- status: approved

### Tab-BR-3: The pinned tabs first

The pinned tabs are together at the left, in the order they were pinned or dragged in; a new tab opens after them.

- upstreams:
  - [Maxim]
- status: proposed

[`Product`]: ../../hub/model/Product.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Library`]: ../../hub/model/Library.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`Deliverable`]: ../../hub/model/Deliverable.md
[`Project`]: ../../hub/model/Project.md
[`TabMode`]: TabMode.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
