# uspecsui

The viewer of the specifications, a desktop app in Rust with Dioxus, and its npm package; its parser, `uspecs-model`, reads a specification as the checker of the skill does.

- root: `projects/rust/uspecsui/`
- stack: Rust, Dioxus, JavaScript
- owner: [library/Maxim]

## Requires

- Rust, `cargo`: builds and tests it, the stable toolchain, its crates pinned in `Cargo.lock`
- Dioxus CLI: packs the app, its version in `README.md`, Build
- Node.js: stages the npm package, `npm/package.json`
- uv, `uv`: runs `uspecs.py` in the parity test

## Commands

- build: `cargo build`
- run: `cargo run -- --profile <folder> <spec>`, a debug build, its settings, state, and log in the folder
- pack: `dx build --release --platform desktop`, for the builds that ship

## Checks

- `cargo clippy --all-targets -- -D warnings`: the lints of Rust, a warning failing it
- `cargo test --workspace`: its tests, and the parity of `uspecs-model` with `uspecs.py`, which compares only with `USPECS_SPECSHUB_CHECK` and `USPECS_SPECSHUB_SPECS` set, as Check of uspecs3-devops sets them; without them it passes, and has compared nothing

## Components

- Model, `crates/uspecs-model/`: reads a specification into its model, its items and their links, which element of a model is a part of which, which goal refines which, which entities link which, and how far each goal, use case, and Scenario is implemented, and each item that writes it itself; checks, in `src/hub/`, the `hub.yml` of a hub, its Library, its deliverables, and its projects, with the messages of `uspecs.py`; finds, in `src/products.rs`, the products that a hub names and the version of the format it names for them; `build.rs` takes the version that it reads from the `SKILL.md` of uspecs3; `tests/parity.rs` checks it against `uspecs.py`
- Hub, `src/hub.rs`, `src/watch.rs`, `src/workspace.rs`, `src/workspace/`, `src/search.rs`: the products of a folder, or of the hub it is in, with its Library, its deliverables, its projects, and the repositories that they are in, read off the UI thread, and read and checked again when their files change; the files of the Scope of each project listed and searched on threads of their own, with the crates of ripgrep
- State, `src/state.rs`, `src/settings.rs`, `src/profile.rs`: what the app keeps between runs, what the person chooses, and the folders that hold both, the log, and the data of the webview, all one with `--profile`
- Launcher, `npm/`, `scripts/`: the npm package, its launcher, and the staging of its app
- Installer, `install/`: installs the alpha on Windows, on macOS, and on Linux
- Packaging, `.cargo/`, `icons/`: what the builds that ship carry, the C runtime linked into the `.exe` of Windows, and the icons of the app, which `icons/build.sh` writes from their SVGs, with the `assets.css` of the design system of the Library

## Subsystems

- [App](subsystems/app.md), `src/app/`, `src/main.rs`, `src/inspect.rs`, `src/anatomy.rs`, `src/remote.rs`, `src/update.rs`, `src/log.rs`, `src/icons.rs`, `src/style/`, `src/vendor/`, `src/uspecsui.css`: the window, its tree of the hub, tabs, pages, drawings, panel, menus, and worksets

## Flows

The App never reads the specifications itself, except the anatomy pages and the styles of the design systems that its drawings load: the Hub reads them off the UI thread and sends it snapshots of the hub.

```mermaid
flowchart TD
  analyst(["Analyst"])
  launcher["Launcher"]
  installer["Installer"]
  packaging["Packaging"]
  app["App"]
  hub["Hub"]
  model["Model"]
  state["State"]
  specs[("Specifications")]:::technology
  uspecs3["uspecs3"]
  git["Git"]
  npm["Npm"]
  github["GitHub"]
  analyst -->|npx uspecsui| launcher
  analyst -->|install.sh, then uspecsui| installer
  launcher -->|the folder to open| app
  installer -->|the folder to open| app
  app -->|the folder, on a thread of its own, the text searched| hub
  specs -->|the paths changed| hub
  hub -->|reads the hub, Library, projects| specs
  hub -->|a product's folder, a hub to check| model
  model -->|reads a product's files, a hub's| specs
  model -->|ls-files, of the code of each project| git
  hub -->|the remote origin of the repository of the hub, once a run| git
  hub -->|snapshots of the hub, matches, off the UI thread| app
  app -->|reads anatomy pages, design systems| specs
  app -->|the window, worksets, settings| state
  packaging -->|assets.css, by icons/build.sh| specs
  app -->|remote get-url origin, rev-parse| git
  app -->|the latest version asked| npm
  app -->|the commit of the tag uspecsui-alpha asked, its archive and SHA256SUMS| github
  model -->|a specification, by uv run in the parity test; the version in SKILL.md, when it is built| uspecs3
  classDef technology fill:#C9E7B7,color:#333
```

## Exposes

- Command line, CLI, `src/main.rs`: opens a specification or a folder of products; `--list` prints a model for the parity test

## Uses

- [uspecs3](../uspecs3/uspecs3.md): `uspecs.py`, which the parity test runs, and the version of SpecsHub in its `SKILL.md`, which the build takes
- Npm (external): the latest version of the package
- GitHub (external): the commit of the tag `uspecsui-alpha`, the newest alpha build, for an alpha build, and its archive and `SHA256SUMS`, which Update and Restart installs
- Git (external): the remote of a folder, for Open on Remote, and that of the repository of the hub, with its default branch, for the URLs of its projects

[library/Maxim]: ../../library/origins/Maxim.md
