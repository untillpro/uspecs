# R-ARCH-2: A desktop app with a webview

uspecsui is a desktop app whose window is a webview, WebView2 on Windows.

- upstreams:
  - [G-14]
  - [USPECSUI]
    - part: README.md; npm/README.md
  - [Maxim]
- status: approved

Rather than a web app, since it grows into an ADE; and rather than a native renderer, since the ADE needs widgets of JavaScript, such as xterm.js and CodeMirror. The app itself is native code, which reads and follows the files with no server.

[G-14]: ../goals/G-14.md
[USPECSUI]: ../origins/USPECSUI.md
[Maxim]: ../origins/Maxim.md
