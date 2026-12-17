# UC-6: Go back or forward

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, Back and Forward
  - [Maxim]
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The analyst has opened another page before
- success_guarantee: The page before, or after, shows at the scroll position it was left at
- minimal_guarantee: Each page is in one [`Tab`] at most

## main

1. [`Analyst`] goes back or forward: by the keys of the system, `⌘[` and `⌘]` on macOS and `Alt+Left` and `Alt+Right` elsewhere, by a click on the buttons of the header, by those of a mouse, or by the menu of a right click on the page
2. System shows the page before, or after, or the page picked from the list of the history, in one history for the window, a page that is gone skipped: in its [`Tab`], or in the preview tab when its tab was closed, at the scroll position it was left at ([Tab-BR-1], [Tab-BR-4])
   - outcomes: [`Tab`]

- ending: success

## 1a. The analyst holds a button of the header, or right-clicks it

1. System shows the list of the history that way, the nearest page first, each page as its tab names it, but those that are gone
2. [`Analyst`] picks a page of the list

- ending: back
- back_to: 2

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tab`]: ../model/Tab.md
[Tab-BR-1]: ../model/Tab.md#tab-br-1-one-tab-per-page
[Tab-BR-4]: ../model/Tab.md#tab-br-4-a-tab-whose-page-is-gone
