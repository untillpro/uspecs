# uspecsui

The viewer of the specifications, a desktop app in Rust with Dioxus, and its npm package; its parser, `uspecs-model`, reads a specification as the checker of the skill does.

- root: `projects/rust/uspecsui/`
- stack: Rust, Dioxus, JavaScript
- owner: Maxim

## Requires

- Rust, `cargo`: builds and tests it, the stable toolchain, its crates pinned in `Cargo.lock`
- Dioxus CLI: packs the app, its version in `README.md`, Build
- Node.js: stages the npm package, `npm/package.json`

## Commands

- build: `cargo build`
- run: `cargo run -- <spec>`, a debug build
- pack: `dx build --release --platform desktop`, for the builds that ship

## Checks

- `cargo clippy --all-targets -- -D warnings`: the lints of Rust, a warning failing it
- `cargo test --workspace`: its tests, and the parity of `uspecs-model` with `uspecs.py`

## Components

- Model, `crates/uspecs-model/`: reads a specification into its model, its items and their links; `tests/parity.rs` checks it against `uspecs.py`
- App, `src/app/`: the window, its tree of the hub, tabs, pages, panel, menus, and worksets
- Hub, `src/hub.rs`, `src/watch.rs`, `src/workspace.rs`, `src/search.rs`: the products of a folder, or of the workspace it is in, with its Library, its deliverables, and its projects, read off the UI thread, and read again when their files change; the files of the Scope of each project listed and searched on threads of their own, with the crates of ripgrep
- State, `src/state.rs`, `src/settings.rs`: what the app keeps between runs, and what the person chooses
- Launcher, `npm/`, `scripts/`: the npm package, its launcher, and the staging of its app
- Installer, `install/`: installs the alpha on Windows and on macOS

## Exposes

- Command line, CLI, `src/main.rs`: opens a specification or a folder of products; `--list` prints a model for the parity test

## Uses

- [uspecs3](../uspecs3/uspecs3.md): `uspecs.py`, which the parity test runs
- Npm (external): the latest version of the package
- Git (external): the remote of a folder, for Open on Remote
