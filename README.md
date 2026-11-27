# uspecsui

A viewer of [uspecs](https://github.com/untillpro/uspecs) specifications, a desktop app in Rust with [Dioxus](https://dioxuslabs.com), distributed through npm as [`uspecsui`](https://www.npmjs.com/package/uspecsui).

For now it opens the folder of a specification and lists its Markdown files by folder, each with its first heading. Windows only for now.

## Run

```text
npx uspecsui path/to/spec
uspecsui --list path/to/spec      print the list, with no window
```

## Build

Needs Rust, and the Dioxus CLI 0.7, `cargo install dioxus-cli --version 0.7.10 --locked`.

```text
dx build --release --platform desktop
```

`.cargo/config.toml` links the Visual C++ runtime into the `.exe`, `+crt-static`, so that it starts on a Windows without the Visual C++ Redistributable; `objdump -p target/dx/uspecsui/release/windows/app/uspecsui.exe` lists no `VCRUNTIME140.dll`.

## Package

`npm pack` and `npm publish` in `npm/` first run `scripts/stage.mjs`, which copies the build and the license into `npm/`, and checks that `Cargo.toml` and `npm/package.json` have the same version.

```text
cd npm
npm pack
npm publish
```
