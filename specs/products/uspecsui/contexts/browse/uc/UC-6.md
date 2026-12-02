# UC-6: Go back or forward

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, Back and Forward
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The analyst has opened another page before
- success_guarantee: The page before, or after, shows at the scroll position it was left at
- minimal_guarantee: Each page is in one [`Tab`] at most

## main

1. [`Analyst`] goes back or forward: Alt+Left or Alt+Right, the buttons of the header, or those of a mouse
2. System shows the page before, or after, in one history for the window: in its [`Tab`], or in the preview tab when its tab was closed, at the scroll position it was left at ([Tab-BR-1])
   - outcomes: [`Tab`]

- ending: success

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tab`]: ../model/Tab.md
[Tab-BR-1]: ../model/Tab.md#tab-br-1-one-tab-per-page
