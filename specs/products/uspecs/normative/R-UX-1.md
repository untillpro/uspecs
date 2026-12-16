# R-UX-1: The workbench of a code editor

The window is laid out as a code editor: an Activity Bar, a side bar with the tree, an editor with tabs and breadcrumbs, and a panel under the editor, as VS Code has them.

- upstreams:
  - [USPECSUI]
    - part: README.md, Tabs, The panel, Sashes, and The Activity Bar
- status: approved
- channels: [`Window`]

Specifications Hub, at the top of the Activity Bar, hides and shows the side bar; the gear, at its bottom, opens the Manage menu. Over the editor, a header has Back and Forward, the hub shown, Open questions and Problems, each with its count of the hub, and Output, which open the panel on their tab, and the counts of the hub. // TODO([Maxim]): contradiction: does the header name and count the hub, as here, or the product of the page open, as its design says, and then what on a page of the Library or of a project, which has no product? Proposed: the hub and its counts, as the tree shows the hub whole

The gaps between the side bar and the editor, and between the editor and the panel, are sashes, which drag to resize them and give their default sizes back on a double click; the tree keeps the whole height. Collapse all, an icon at the right end of the line Products, the root of the tree, as VS Code has Collapse Folders on the line of the root of its tree, closes the tree to the collections of the product, closed, and leaves every filter as it is, and the bar of the tree keeps only what filters what it shows, Starred only and the worksets; every action that folds many at once, on the bar of the sections of a page, in the head of Paths, and in the glossary, is that icon too, its name its tooltip, and the icon Expand all, with a plus, while all are folded, where it unfolds them. A notification shows at the bottom right, one at a time, until it is closed.

[USPECSUI]: ../origins/USPECSUI.md
[`Window`]: ../channels/Window.md
[Maxim]: ../origins/Maxim.md
