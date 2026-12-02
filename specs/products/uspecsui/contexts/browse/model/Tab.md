# Tab

A tab of the editor, which shows a page: the Product page of a product, the page of an item, or that of a group; one strip of tabs for every product of the hub.

- status: approved
- type: Entity
- identity: its page, within the specification open
- fields:
  - page: [`Product`] | [`Item`] | [`Group`], what it shows
  - scroll: decimal, its scroll position, in pixels of the page
  - active: bool, whether it is the tab shown; one is
- states:
  - Preview -> Regular: its page is picked again, or the tab is double-clicked

A preview tab, its title in italic, is reused by the next pick; a regular tab stays. The product shown in the tree is the product of the active tab.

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

[`Product`]: ../../hub/model/Product.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[USPECSUI]: ../../../origins/USPECSUI.md
