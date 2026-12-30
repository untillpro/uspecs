# App

The window of the app: its tree of the hub, its tabs and pages, the drawings of the design, the panel, the menus, the worksets, and Find in the page, drawn with Dioxus from the snapshots of the hub.

- path: `src/app/`

## Components

- Window, `src/main.rs`, `src/inspect.rs`, `src/app/mod.rs`, `src/app/window.rs`, `src/app/shown.rs`, `src/app/session.rs`, `src/app/controls.rs`, `src/app/gone.rs`, `src/app/tabs.rs`, `src/app/bars.rs`, `src/app/saved.rs`, `src/icons.rs`, `src/style/`, `src/uspecsui.css`: `State` of `session.rs` and `Controls` of `controls.rs`, the signals of the window, given every part as a context; its tabs, its history, its bars, and what it keeps between runs; the tabs whose pages are gone kept by `gone.rs`, with their places, until the pages are back; `main.rs` reads the arguments, the state, and the settings before it opens; `inspect.rs` sets what every window has, the menu of the webview on Shift and a right click and the developer tools on F12 among it, by a script that every page drawn in a frame has too; and `mod.rs` joins the styles in the order of their cascade
- Tree, `src/app/tree.rs`, `src/app/tree/`, `src/app/hubtree.rs`, `src/app/hubtree/`: the products and their collections, then the Library, the deliverables, and the projects of a hub, under their repositories; a group open by its key in `State::expanded`; the search by contents of the files of the hub itself, its Library, deliverables, and projects, in `hubtree/found.rs`
- Pages, `src/app/pages.rs`, `src/app/pages/`, `src/app/hubpages.rs`, `src/app/hubpages/`, `src/app/body.rs`, `src/app/sections.rs`, `src/app/usecase.rs`, `src/app/progress.rs`, `src/app/contradictions.rs`, `src/app/glossary.rs`, `src/app/links.rs`, `src/app/files.rs`, `src/app/components.rs`, `src/app/components/`: the page of the active tab, a product's from its model, a hub's from its Markdown; the section Components of a design system, its cards, all their thumbnails drawn in one sandboxed frame, when it shows, fitted to its width, and searched within, under the groups of the index of its `components/`, which the script of the page keeps folded per design system; the files of projects in `State::files`; inline links resolved as `uspecs.py` resolves them
- Drawings, `src/app/drawing.rs`, `src/app/places.rs`, `src/app/diagrams.rs`, `src/app/er.rs`, `src/app/er/`, `src/app/zoom.rs`, `src/anatomy.rs`, `src/vendor/`: the drawings of the design in a sandboxed frame; the places of a component in them, found by `places.rs`, the thumbnails inside a section of components left out; an anatomy page in a window of its own, under the protocol `anatomy`, as `dioxus` cancels its frame; Mermaid, vendored, its version in `diagrams.rs`; the ER diagram of a model, drawn by Mermaid, its preview on the page of the model, and a window of its own, with a DOM and signals of its own, which the main one tells of a change by a channel; `zoom.rs`, the one zoom of every diagram, and that of every window, by the zoom of its webview, with the bubble that shows it
- Panel, `src/app/panel.rs`, `src/app/panel/`, `src/log.rs`: the open questions and the problems of the whole hub, whatever the tree shows, and Output, the lines read back of the log that `log.rs` writes, a file a day, for every part through `tracing`
- Menus, `src/app/menus.rs`, `src/app/menus/`, `src/remote.rs`, `src/update.rs`: the menu of a right click, with Open on Remote, which asks git for the remote `origin`, but for a repository, and the code of a project, whose URL the Hub knows; the Manage menu, its settings, and the check for updates; Update and Restart, which `update.rs` installs off the UI thread as `install/install.sh` does, [uspecsui/CR-2]
- Worksets, `src/app/worksets.rs`: the sets of items and groups that the tree shows, in `State::worksets`, and the stars
- Find, `src/app/find.rs`: Find in the page, a script outside the nodes that Dioxus draws, its marks by the CSS Custom Highlight API; Ctrl+Shift+F hands over to the search of the tree by contents

## Flows

The Window holds the state of the window, the signals of `State` and `Controls`, which every part reads as a context and changes; a page opens by `State::open`, which the Window places in a tab, and a part draws another inside its own, but never acts on another except through those signals. Only the Window takes the snapshots and the matches of the Hub, and saves the window to State; the Menus save the settings. The Window is a foundation part, with a diagram of its own.

```mermaid
flowchart TD
  tree["Tree"]
  pages["Pages"]
  drawings["Drawings"]
  menus["Menus"]
  hub["Hub"]
  state["State"]
  specs[("Specifications")]:::technology
  git["Git"]
  npm["Npm"]
  github["GitHub"]
  tree -->|ContextMenu, a right click on a row| menus
  pages -->|a folder or a file of a project, off the UI thread| hub
  pages -->|an interaction context, a component, a diagram| drawings
  drawings -->|reads anatomy pages, design systems| specs
  menus -->|Settings| state
  menus -->|remote get-url origin, rev-parse| git
  menus -->|the latest version asked| npm
  menus -->|the commit of the tag uspecsui-alpha asked, its archive and SHA256SUMS| github
  classDef technology fill:#C9E7B7,color:#333
```

### Window

What every other part opens a page through, and the one part that takes the snapshots and the matches of the Hub, and saves the window.

```mermaid
flowchart TD
  starters["Launcher, Installer"]
  window["Window"]
  tree["Tree"]
  pages["Pages"]
  drawings["Drawings"]
  panel["Panel"]
  menus["Menus"]
  worksets["Worksets"]
  find["Find"]
  hub["Hub"]
  state["State"]
  starters -->|the folder to open| window
  window -->|the folder, the text searched| hub
  hub -->|snapshots, search::Batch, off the UI thread| window
  window -->|state::Window, Layout, Status| state
  window -->|ContextMenu, a right click on the page or a tab| menus
  window -->|close the windows of anatomies and of ER diagrams| drawings
  tree -->|Page, by State::open| window
  pages -->|Page, by State::open| window
  drawings -->|Page, by State::open| window
  panel -->|Page, by State::open| window
  menus -->|Back, Forward, a tab closed| window
  worksets -->|state::Worksets, stars| window
  find -->|SearchBy::Contents, unfold:key| window
```
