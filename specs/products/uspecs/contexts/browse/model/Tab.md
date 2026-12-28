# Tab

A tab of the editor, which shows a page: the Product page of a product, the page of an item, of a group, of a Feature, or of a glossary, or one of the Library, of a deliverable, of a repository, or of a project; one strip of tabs for every product of the hub.

- status: approved
- type: Entity
- identity: its page, within the specification open
- fields:
  - page: [`Product`] | [`Item`] | [`Group`] | [`Library`] | [`RuleSet`] | [`DesignSystem`] | [`Deliverable`] | [`Repository`] | [`Project`], what it shows; the glossary and a Feature of a product, a kind of the Library, a component of a [`DesignSystem`], a rule of a rule set, and the Architecture, the Scope, a component, a subsystem, or a file of a project too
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

### Tab-BR-4: A tab whose page is gone

A tab whose page is gone while the window is open, its item deleted or renamed, as a switch of the branch does to many at once, closes, and opens again, as it was and in its place, when the page comes back while the window is still open.

- upstreams:
  - [Maxim]
- status: approved

When the tab closed is the active one, the tab used before it becomes active, or, with none left, the Product page of the first product opens ([Tab-BR-2]); a tab that comes back does not become active.

[`Product`]: ../../hub/model/Product.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Library`]: ../../hub/model/Library.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`DesignSystem`]: ../../hub/model/DesignSystem.md
[`Deliverable`]: ../../hub/model/Deliverable.md
[`Repository`]: ../../hub/model/Repository.md
[`Project`]: ../../hub/model/Project.md
[`TabMode`]: TabMode.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
[Tab-BR-2]: #tab-br-2-the-last-tab-stays
