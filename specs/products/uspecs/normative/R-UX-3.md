# R-UX-3: One zoom everywhere

What can be zoomed is zoomed in one way, wherever it is: a window whole as a browser zooms a page, by its keys and by the wheel with Ctrl; and a diagram or a drawing by its Zoom out, Zoom in, and Fit, in this order and with the same icons, or by the wheel with Ctrl over it.

- upstreams: [G-5], [Maxim]
- status: approved
- channels: [`Window`]

On macOS, Cmd is as Ctrl here.

- A window: Ctrl and `+` or `-` zoom all that it shows, its text and its icons too, by the steps of a browser, from 50% to 300%, and Ctrl and `0` gives 100% back; one zoom for every window of a run of uspecsui, kept in its [`Settings`], which the runs started after it take ([Settings-BR-2]). The window of an anatomy has the zoom, and hears no keys and no wheel of its own
- The wheel with Ctrl over anything in a window but a diagram or a drawing: the window too, a step for each notch. What the wheel starts over, it zooms until it pauses, so that a window zoomed, whose diagrams move under the pointer, is not left for one of them halfway
- The zoom of a window is shown as it changes, in a bubble at the top right of the window where it was asked for, for 3 seconds, and as long as the pointer is on it: the percentage, Zoom out, Zoom in, and Reset, which gives 100% back; a step past the last one shows it too. A diagram and a drawing show no bubble, and their zoom is not kept
- A diagram, of Mermaid or of a model, on a page: the wheel with Ctrl zooms it at the pointer, while the wheel alone scrolls the page, and a drag moves it; its place on the page keeps its size, so that the page stays still
- A diagram over the window, or in a window of its own: the same, and the wheel alone zooms it too, as nothing scrolls there, and so do `+`, `-`, and `0` alone, but while one types in its filter
- A drawing of the design: by steps of 25%, from 25% to 200%, and to its real size by a click on its percentage

A right-click menu, and its submenu, stay whole in the window at any zoom: at the point clicked, or as near to it as they fit.

No click on a diagram zooms it, and none but a click on a button that says so opens a window, so that the pointer over a diagram is a hand, as a drag moves it, and never a lens.

[G-5]: ../goals/G-5.md
[Maxim]: ../origins/Maxim.md
[`Window`]: ../channels/Window.md
[`Settings`]: ../contexts/manage/model/Settings.md
[Settings-BR-2]: ../contexts/manage/model/Settings.md#settings-br-2-a-setting-changed-and-the-other-runs
