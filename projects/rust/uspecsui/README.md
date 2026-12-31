# uspecsui

A viewer of [uspecs](https://github.com/untillpro/uspecs) specifications for the people who design systems, a desktop app in Rust with [Dioxus](https://dioxuslabs.com), distributed through npm as [`uspecsui`](https://www.npmjs.com/package/uspecsui), for Windows, and as an [alpha](#alpha), for Windows, for macOS on Apple Silicon, and for Linux on x64. It reads the model of a specification, not its files: the items by context and by type, and the page of each item, with what it links and what links it.

## Run

```text
npx uspecsui path/to/spec                 the version on npm
cargo run -- path/to/spec                 this one, from the repository
cargo run -- path/to/hub                  every product of a specifications hub
cargo run -- --open shop:UC-3 path/to/hub
cargo run -- --list path/to/spec
cargo run -- --verbose path/to/spec       the debug lines in the log too
cargo run -- --profile path/to/folder path/to/spec
```

With `--profile`, uspecsui keeps its settings, its state, its log, and the data of the webview in that folder, made when it is missing, so that a run to develop it, or to test it, leaves yours as they are; the title of the window names the folder. A debug build without it keeps them in `uspecsui-dev` in place of `uspecsui`.

A local run is a debug build, which rebuilds in seconds; the release profile, with `lto` and one codegen unit, takes minutes, and is for the builds that ship, [Build](#build), which the workflows make.

To inspect what a window shows, hold Shift and right-click it: the menu of the webview, with Inspect, which opens the developer tools at the element clicked; F12 opens them with none selected. Both work in every build, the alpha too.

A folder of SpecsHub products, or a folder with `products/` or `specs/products/` that holds them, opens every product, one at a time; a folder that is one product opens alone; `npx uspecsui` at the root of this repo opens its own specification.

## Alpha

The newest build of `main`, for Windows on x64, for macOS on Apple Silicon, and for Linux on x64, in the prerelease [`uspecsui-alpha`](https://github.com/untillpro/uspecs/releases/tag/uspecsui-alpha), titled with the version of `Cargo.toml`, which the workflow `uspecsui` makes again on every push to `main` that changes what it is built from; a push that changes `install/install.sh` alone uploads it into the release, and builds nothing. On a Mac and on Linux in a terminal, and on Windows in Git Bash or another shell of MSYS2:

```text
curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh
```

Run again, it installs the newest build. It keeps each build in `~/.uspecsui/builds/`, points `~/.uspecsui/current` to the one installed, a symlink on macOS and Linux and a junction on Windows, and puts `~/.uspecsui/current/bin` on `PATH`, in `~/.zprofile`, or in `~/.bash_profile` for bash, on Linux in `~/.zshrc` or `~/.bashrc`, any other shell there being told what to add, and on Windows in the PATH of the user too, and tells where; in a new terminal, `uspecsui` then runs as `npx uspecsui` does. On Windows, it runs from Git Bash, cmd, and PowerShell, and its window needs the WebView2 Runtime, which Windows 11 has; in cmd and PowerShell, what it prints shows in the terminal, yet does not reach a file or a pipe, as Windows hands them to no app with a window. On Linux, it needs glibc 2.35 or later, as Ubuntu 22.04 and Debian 12 have, and WebKitGTK 4.1, which `install.sh` tells how to install when it is missing. `install/` holds `install.sh`, `uspecsui`, the wrapper that starts the app, and `uspecsui.cmd`, the same for cmd and PowerShell, in the archive for Windows: what prints is waited for, and a window frees the terminal at once.

## What it does

What uspecsui does, and why, is in the specification of the product uspecs, [specs/products/uspecs](../../../specs/products/uspecs), written in SpecsHub and opened by uspecsui itself: its goals, its use cases by context, the hub, browsing, worksets, the panel, and the Manage menu, with their Scenarios; its rules; and, as proposed items, what is planned, the terminals, the coding agents, and voice input. Its look is its design system, the stylesheet `src/uspecsui.css` and the line icons of `src/icons.rs`, and the design of its window is in its specification, [design](../../../specs/products/uspecs/design): its tokens, in its design system in the Library, [design-systems/uspecs](../../../specs/library/design-systems/uspecs), which `scripts/tokens.mjs` writes into the stylesheet after the checker, its components, and the interaction contexts of the window, each drawn. A change of the app goes in one commit with the change of its specification.

## Layout

- `crates/uspecs-model`: the parser, with no UI. It reads a specification in the version of SpecsHub that the skill uspecs-specshub writes when it is built, `SPECSHUB`, which `build.rs` takes from its `SKILL.md`, its design too, as the loader of `uspecs.py` of the uspecs-specshub skill reads it, line by line, every file on a thread of its own, and keeps the files it read, so that a reload reads only those that changed; it links the items into a model, an immutable snapshot that the UI reads; and, in `src/hub/`, the checks of a specifications hub beside its products, its `hub.yml`, its Library, its deliverables, and its projects, the code of each as Git lists it, rule by rule as `uspecs.py` makes them, with its messages
- `src`: the app; `app/` the window, `mod.rs` its pages, `session.rs` its state and how pages open, `controls.rs` its menus, its dialog, and its sashes, `gone.rs` the tabs whose pages are gone, until they are back, `window.rs` its root, `shown.rs` what it shows as it opens, and a module per part, a large one with its parts in a folder of the same name: `bars.rs` the header and the activity bar, `tree.rs` the tree, `worksets.rs` the worksets, `tabs.rs` the tabs and the breadcrumbs, `pages.rs` the pages, `sections.rs` the sections of the page of an item and their bar, `usecase.rs` the conditions and the paths of a use case, `progress.rs` how far a goal, a use case, and a Scenario are implemented, from the flags of the Scenarios, `contradictions.rs` what an item contradicts in its sources, as it states, `body.rs` the body of an item on its page, `links.rs` the inline links of a text, each opening what it names, `drawing.rs` the drawings of the design, `diagrams.rs` the diagrams in the texts, `er.rs` the ER diagram of a model, its preview and its window, `zoom.rs` the zoom of the diagrams and of the windows, `panel.rs` the panel, `menus.rs` the menus and the notification, and `saved.rs` the state it keeps between runs; `anatomy.rs` the window of an anatomy; `inspect.rs` what every window has, the menu of the webview on Shift and a right click, and the developer tools on F12; `remote.rs` Open on Remote; `hub.rs` finds the products of the folder opened and names their items; `watch.rs` reads the products off the UI thread, each with a loader of its own, and sends each hub of their models to the window; `state.rs` reads and writes the state between runs; `settings.rs` the settings; `profile.rs` the folders that hold them, the log, and the data of the webview; `icons.rs` the line icons of the design system; `uspecsui.css` is the stylesheet of the design system, its tokens those of the design of the specification, and `style/` the layout of the app on it, in parts that `app/mod.rs` joins in the order of their cascade
- `specs/products/uspecs`, at the root of the repository: the specification of the product uspecs, which describes uspecsui, in SpecsHub

## Build

Needs Rust with the component `llvm-tools`, which `dx` strips the binary with, `rustup component add llvm-tools`, and the Dioxus CLI 0.7, `cargo install dioxus-cli --version 0.7.10 --locked`.

```text
dx build --release --platform desktop
```

On Windows it makes `target/dx/uspecsui/release/windows/app/uspecsui.exe`; on a Mac, `target/dx/uspecsui/release/macos/Uspecsui.app`; on Linux, `target/dx/uspecsui/release/linux/app/uspecsui`, which needs `libwebkit2gtk-4.1-dev`, `libxdo-dev`, and `libssl-dev` to build, by their names on Debian and Ubuntu. Without `llvm-tools`, `dx` exits `0` with no binary in the build.

`.cargo/config.toml` links the Visual C++ runtime into the `.exe`, `+crt-static`, so that it starts on a Windows without the Visual C++ Redistributable; `objdump -p target/dx/uspecsui/release/windows/app/uspecsui.exe` lists no `VCRUNTIME140.dll`.

## Test

```text
cargo test --workspace
```

The parity test compares the parser with `uspecs.py`: the same number of items, and no problem where `uspecs.py` reports no error. It runs when `USPECS_SPECSHUB_CHECK` names `uspecs.py`, and `USPECS_SPECSHUB_SPECS` the folders of specifications, separated by `;`, and needs `uv`:

```text
USPECS_SPECSHUB_CHECK=../../../.claude/skills/uspecs-specshub/scripts/uspecs.py USPECS_SPECSHUB_SPECS="../../../.claude/skills/uspecs-specshub/examples/shop/specs/products/ordering;../../../specs/products/uspecs" cargo test -p uspecs-model --test parity -- --nocapture
```

## Package

`npm pack` and `npm publish` in `npm/` first run `scripts/stage.mjs`, which copies the build and the license into `npm/`, and checks that `Cargo.toml` and `npm/package.json` have the same version.

```text
cd npm
npm pack
npm publish
```
