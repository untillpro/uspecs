# R-UX-1: The workbench of a code editor

The window is laid out as a code editor: an Activity Bar, a side bar with the tree, an editor with tabs and breadcrumbs, and a panel under the editor, as VS Code has them.

- upstreams:
  - [USPECSUI]
    - part: README.md, Tabs, The panel, Sashes, and The Activity Bar
- status: approved
- channels: [`Window`]

Spec Hub, at the top of the Activity Bar, hides and shows the side bar; the gear, at its bottom, opens the Manage menu. Over the editor, a header has Back and Forward, the product shown, Open questions and Problems, each with its count, and Output, which open the panel on their tab, and the counts of the product shown. The gaps between the side bar and the editor, and between the editor and the panel, are sashes, which drag to resize them and give their default sizes back on a double click; the tree keeps the whole height. L1, L2, and L3 open the tree to the collections of the product, closed, open, or open with their groups, subfolders, and contexts open too, and leave every filter as it is. A notification shows at the bottom right, one at a time, until it is closed.

[USPECSUI]: ../origins/USPECSUI.md
[`Window`]: ../channels/Window.md
