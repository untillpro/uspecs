# Shell

The window on a desktop: on the left, the activity bar, with Spec Hub, its one view, and the gear of the Manage menu at its foot, then the side bar, with the tree of the product shown, its worksets, and its search; on the right, the editor, the pages of items in tabs, with the breadcrumbs under them, and the panel under the editor when it is open, the open questions, the problems, or the log; over them, the header of the window, with Back and Forward, the product, and the buttons of the panel. The window opens as the last run left it for the specification, or at the Product page.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs, src/uspecsui.css
- status: approved
- component: [`Window/Frame`]
- start:
  - [`Window/Product`], when the window opens on a specification that no run has left a page of
- themes: warm-light, warm-dark, light, dark
- ds: uspecs

[USPECSUI]: ../../../origins/USPECSUI.md
[`Window/Frame`]: ds/components/Frame.md
[`Window/Product`]: ic/Product.md
