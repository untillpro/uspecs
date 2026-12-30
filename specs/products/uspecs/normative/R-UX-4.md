# R-UX-4: The developer tools as in a browser

The developer tools of the webview open from any window, in every build, as those of a browser do: by Inspect in the menu of the webview, which a right click with Shift held shows, at the element clicked, or by F12, with none selected.

- upstreams:
  - [G-15]
    - description: whoever works on the look inspects the build that they have, with no tools of our own
  - [Maxim]
- status: approved
- channels: [`Window`]

It is a convention, with no setting: whoever works on the look of uspecsui inspects the build they have installed. On a Mac, Ctrl and a click is a right click here too.

- Shift and a right click comes before any menu of uspecsui: over the page, a row of the tree, a tab, a workset, a line of the panel, a drawing, and in the window of an anatomy or of an ER diagram
- With no Shift, the menu of the webview never shows: a right click shows the menu of uspecsui, or nothing where uspecsui has none
- F12 opens them wherever the focus is, in a drawing too

[G-15]: ../goals/G-15.md
[Maxim]: ../origins/Maxim.md
[`Window`]: ../channels/Window.md
