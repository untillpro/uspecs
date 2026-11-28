# uspecsui

A viewer of [uspecs](https://github.com/untillpro/uspecs) specifications for the people who design systems, a desktop app in Rust with [Dioxus](https://dioxuslabs.com), distributed through npm as [`uspecsui`](https://www.npmjs.com/package/uspecsui). It reads the model of a specification, not its files: the items by context and by type, and the page of each item, with what it links and what links it. Windows only for now.

## Run

```text
npx uspecsui path/to/spec                 the version on npm, 0.1, lists the files
cargo run --release -- path/to/spec       this one, from the repository
cargo run --release -- --open UC-3 path/to/spec
cargo run --release -- --list path/to/spec
```

- The model browser, on the left: the items of the root by folder, then each context with its model, its use cases, and its Scenarios; each with its status, its problems, and its `// TODO` marks; the filter finds an item by its ID or its name
- The page of an item, on the right: its fields, with every link clickable; for an Entity, its states with the use cases that set them and those that need them; for a use case, its paths and steps; then what it links, the upstreams marked, and what links it, with the steps that do; its open questions and its problems
- The page of the product: the items by kind, every problem, and every open question
- The window follows the files: a change is read again within 50 ms of the last write, only the files that changed
- Stars: the `☆` of a row, of the head of a group, or of a page stars an item, a collection, a topic, or a Context, and `★` on the bar of the tree shows only what is starred, a group whole, with the groups that hold it
- Views: a state of the tree saved under a name, its open groups, its filter, and whether it shows only the items starred, on the bar of the tree or in its menu `Views ▾`; `+` saves one, a click sets the tree to it, dragging reorders the views and moves them between the bar and the menu, and a right click renames, updates, moves, or deletes one
- The window opens as it was closed: its position, its size, and maximized or not; for each specification, the page at its scroll position, the groups of the tree that are open and its filter, and the panel with its filters; kept in `~/.local/state/uspecsui/state.json`, the place of the [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/) for the state of an app, or in `$XDG_STATE_HOME/uspecsui`

## Layout

- `crates/uspecs-model`: the parser, with no UI. It reads a TypePRD specification as the loader of `check.py` of the typeprd skill reads it, line by line, every file on a thread of its own, and keeps the files it read, so that a reload reads only those that changed; it links the items into a model, an immutable snapshot that the UI reads
- `src`: the app; `watch.rs` reads the specification off the UI thread and sends each model to the window; `state.rs` reads and writes the state between runs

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
