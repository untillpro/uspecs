# UC-8: Close a tab

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, Tabs
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: Two tabs or more are open
- success_guarantee: The [`Tab`] is closed, and another is active
- minimal_guarantee: One [`Tab`] at least is open

## main

1. [`Analyst`] closes a [`Tab`], by its × or a middle click
2. System closes the [`Tab`], and, when it was the active one, shows the tab used before it ([Tab-BR-2])
   - outcomes: deleted [`Tab`]

- ending: success

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tab`]: ../model/Tab.md
[Tab-BR-2]: ../model/Tab.md#tab-br-2-the-last-tab-stays
