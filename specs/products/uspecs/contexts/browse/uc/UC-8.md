# UC-8: Close a tab

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, Tabs
  - [Maxim]
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: Two tabs or more are open
- success_guarantee: The [`Tab`] is closed, and another is active
- minimal_guarantee: One [`Tab`] at least is open

## main

1. [`Analyst`] closes a [`Tab`], by its ×, a middle click, or Close in the menu of its right click; a pinned one by Close alone
2. System closes the [`Tab`], and, when it was the active one, shows the tab used before it ([Tab-BR-2])
   - outcomes: deleted [`Tab`]

- ending: success

## 1a. The analyst chooses Close Others, or Close to the Right, in the menu of a right click on a tab

1. System closes every other [`Tab`], or those to the right of it, but the pinned ones, and, when the active one was among them, shows the tab of the menu ([Tab-BR-2])
   - outcomes: deleted [`Tab`]

- ending: success

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tab`]: ../model/Tab.md
[Tab-BR-2]: ../model/Tab.md#tab-br-2-the-last-tab-stays
