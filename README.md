# uspecsui

A viewer of [uspecs](https://github.com/untillpro/uspecs) specifications for the people who design systems, a desktop app in Rust with [Dioxus](https://dioxuslabs.com), distributed through npm as [`uspecsui`](https://www.npmjs.com/package/uspecsui). It reads the model of a specification, not its files: the items by context and by type, and the page of each item, with what it links and what links it. Windows only for now.

## Run

```text
npx uspecsui path/to/spec                 the version on npm
cargo run --release -- path/to/spec       this one, from the repository
cargo run --release -- path/to/hub        every product of a spec hub
cargo run --release -- --open shop:UC-3 path/to/hub
cargo run --release -- --list path/to/spec
cargo run --release -- --verbose path/to/spec    the debug lines in the log too
```

- A spec hub: a folder whose subfolders are TypePRD products, or a folder with `products/` that holds them, as a repository of specifications has them, reads every product, each followed on its own, and shows one at a time, which the heading Products of the tree switches; a product that comes or goes while the window is open, by a pull or a switch of the branch, is picked up; a folder that is one product opens as a hub of one
- An item is named by its product, the name of its folder, and its qualified ID, `shop:UC-3`, and a group by its product and its path, `shop:actors/guests`, in `--open`, the stars, the worksets, and the state; links stay within a product
- The model browser, on the left: the items of the root by folder, then each context with its model, its use cases, and its Scenarios; each with its status, its problems, and its `// TODO` marks
- The search, under the bar of the tree, in the same tree, over the product shown: Names finds the items by their ID or name, and Contents by their text, their descriptions, fields, steps, and rules, with the lines that match under each item; a click on a line opens the item with the match selected
- The page of an item, on the right: its fields, with every link clickable; for a model element, the fields it holds as a table of Field, Type, and Note, the identity of an Entity first, after a key, how many values a field holds after its type, and the inner fields of an inline ValueObject under it; for an Entity, its states with the use cases that set them and those that need them; for a use case, its paths and steps; then what it links, the upstreams marked, and what links it, with the steps that do; its open questions and its problems
- The page of a product: the items by kind, every problem, and every open question, and the star of the product; in its kind line, the version of the format it is written in, `specshub 0.7`, from the frontmatter of its `README.md`
- TypePRD specshub 0.7: access rules with their grants, role groups, entity groups and lookups, and outcomes that create, delete, or name the fields they write; a specification of a newer version opens as far as uspecsui reads it, with a notification and the command that updates uspecsui, and one with no frontmatter gets BR-29 in Problems, as `check.py` reports it
- Tabs, as a code editor has them, with the breadcrumbs of the page under them: a click on a row or a link opens the item in the preview tab, its title in italic, which the next click reuses; Ctrl+click opens it in a new regular tab; a click on an item already open goes to its tab, and a second click, or a double click on the tab, makes the preview a regular tab; a tab closes with its ×, or a middle click, but the last one; one strip for every product, the tree showing the product of the active tab
- Back and Forward, Alt+Left and Alt+Right, and the back and forward buttons of a mouse, go through one history for the window, as VS Code's: the page before, in its tab, or in the preview tab when its tab was closed
- The panel, under the page: the open questions and the problems of the product shown, of the items that the tree shows, as its search, Starred only, and the workset shown leave it, of all its items when nothing filters it; with a count of how many of all it shows
- The window follows the files: a change is read again within 50 ms of the last write, only the files that changed
- The tree starts with the row `Specification Hub`, which names what the window shows, then the heading Products, which names the product shown in a switch, its collections right under it; the menu of the switch lists every product, and a click on another shows it, at the page last left in it, or at its Product page; `L1` shows the collections closed, and `L2` open; with nothing saved, the Product page of the first product opens
- Worksets and Starred hold the items of every product; the tree shows those of the product shown
- Stars: the star of a row, of the head of a group, or of a page stars an item, a collection, a topic, a Context, or the product, in Starred, the one set of stars; Starred only shows only what is starred, a group whole, with the groups that hold it
- Worksets: named lists of items and groups, on the bar of the tree or in its menu `Worksets ▾`; `+` makes one of the starred items, which leave Starred; a click shows its items in place in the tree, turning Starred only off, and a click again shows the whole tree; a right click adds or removes the item open, renames, moves, or deletes one, and dragging reorders the worksets and moves them between the bar and the menu. The views of 0.3.0 are dropped, and its stars stay
- The look of its design system: two looks, Warm, the default, and Code editor, each light or dark, from the system or set, with kind tiles, line icons, and the icons of the folders; chosen in the Manage menu of the gear, at the bottom of the Activity Bar, under Themes, as VS Code has it, and kept in `~/.config/uspecsui/settings.json`, or in `$XDG_CONFIG_HOME/uspecsui`
- The Activity Bar: Spec Hub at its top, a click on which hides and shows the side bar, and the gear at its bottom; its Manage menu has Themes and Check for Updates, which asks npm for the latest `uspecsui` and answers in a notification at the bottom right, with the command that updates it to copy
- The log: a file a day, `uspecsui.2026-11-30.log`, in `~/.local/state/uspecsui/logs`, or `$XDG_STATE_HOME/uspecsui/logs`, the last 7 kept, at most 5 MB a day; each line its time, its process, its level, and its message: the start of a run with its folder and its repo, each read of the files, every failure of the state, the settings, git, npm, and the watcher, a panic with its backtrace, the errors of the page, and the warnings of Dioxus; `info` and up, `debug` with `--verbose` or `USPECSUI_LOG=debug`; written as each line comes, so that a crash leaves its last lines
- Output, a tab of the panel, from the header or the Manage menu: the log, live, over This run, Last hour, Today, or 7 days, by its levels, with Copy, which copies the lines shown, the version and the folder first; Open Log Folder in the Manage menu
- The npm launcher gives the terminal back once the window opens; `--list`, `--version`, and `--help` print and are waited for, and a folder that is not one is told in the terminal
- Sashes: the gaps between the tree and the page, and between the page and the panel, with a grip; dragged, they resize the tree, from 170px to half the window, and the panel, from 100px to all of the right side but 160px; a double click gives the default back, the tree 288px wide and the panel a third of the right side
- The window opens as it was closed: its position, its size, and maximized or not; the width of the tree and the height of the panel; for each specification, a product or a hub, by its repo and the path in it of the folder whose products it shows, so that every checkout of the repo shares it, or by its folder outside a repo, a hub apart from each of its products opened alone, the tabs, each at its scroll position, with the active one, and the page last left in each product, the groups of the tree that are open and its filter, and the panel with its filters; kept in `~/.local/state/uspecsui/state.json`, the place of the [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/) for the state of an app, or in `$XDG_STATE_HOME/uspecsui`

## Layout

- `crates/uspecs-model`: the parser, with no UI. It reads a TypePRD specification of specshub 0.7, the version of the format, as the loader of `check.py` of the typeprd skill reads it, line by line, every file on a thread of its own, and keeps the files it read, so that a reload reads only those that changed; it links the items into a model, an immutable snapshot that the UI reads
- `src`: the app; `hub.rs` finds the products of the folder opened and names their items; `watch.rs` reads the products off the UI thread, each with a loader of its own, and sends each hub of their models to the window; `state.rs` reads and writes the state between runs; `settings.rs` the settings; `icons.rs` the line icons of the design system; `uspecsui.css` is the stylesheet of the design system, as it has it, and `style.css` the layout of the app on it

## Build

Needs Rust, and the Dioxus CLI 0.7, `cargo install dioxus-cli --version 0.7.10 --locked`.

```text
dx build --release --platform desktop
```

`.cargo/config.toml` links the Visual C++ runtime into the `.exe`, `+crt-static`, so that it starts on a Windows without the Visual C++ Redistributable; `objdump -p target/dx/uspecsui/release/windows/app/uspecsui.exe` lists no `VCRUNTIME140.dll`.

## Test

```text
cargo test --workspace
```

The parity test compares the parser with `check.py`: the same number of items, and no problem where `check.py` reports no error. It runs when `TYPEPRD_CHECK` names `check.py`, and `TYPEPRD_SPECS` the folders of specifications, separated by `;`, and needs `uv`:

```text
TYPEPRD_CHECK=path/to/typeprd/scripts/check.py TYPEPRD_SPECS="spec1;spec2" cargo test --workspace -- --nocapture
```

## Package

`npm pack` and `npm publish` in `npm/` first run `scripts/stage.mjs`, which copies the build and the license into `npm/`, and checks that `Cargo.toml` and `npm/package.json` have the same version.

```text
cd npm
npm pack
npm publish
```
