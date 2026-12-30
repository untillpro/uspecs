# uspecs

uspecs is a framework for AI-assisted software engineering: it manages the design of products and of projects, a knowledge base, and issues, through repository-local artifacts and agent workflows.

## uspecs 3

uspecs 3 is built here, on `main`. Its first part is the skill `uspecs-specshub`, which edits and checks specifications in SpecsHub, a typed language for the specifications of products and of the software projects that implement them.

It is the plugin `specshub-alpha`, and its marketplace is [uspecs/uspecs3-plugins-alpha](https://github.com/uspecs/uspecs3-plugins-alpha), generated from this repository: the newest commit of `main` is delivered there once it passes the checks, and is a new version, which an update brings, when the plugin has changed.

Claude Code:

```sh
claude plugin marketplace add uspecs/uspecs3-plugins-alpha
claude plugin install specshub-alpha@uspecs3-plugins-alpha
```

Codex:

```sh
codex plugin marketplace add uspecs/uspecs3-plugins-alpha
codex plugin add specshub-alpha@uspecs3-plugins-alpha
```

To update: `claude plugin marketplace update uspecs3-plugins-alpha`, then `claude plugin update specshub-alpha@uspecs3-plugins-alpha`; in Codex, `codex plugin marketplace upgrade uspecs3-plugins-alpha`.

The plugin was `uspecs3`, from this repository, before: [how to switch](https://github.com/uspecs/uspecs3-plugins-alpha#switch-from-uspecs3).

## uspecsui

uspecsui, the viewer of specifications, as an alpha, the newest build of `main`, for Windows, for macOS on Apple Silicon, and for Linux on x64. On a Mac and on Linux in a terminal, and on Windows in Git Bash:

```sh
curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh
```

Then, in a new terminal, on Windows in Git Bash, cmd, or PowerShell, `uspecsui path/to/spec` opens a specification, and `uspecsui path/to/hub` every product of a spec hub; run the line again for the newest build. Its version on npm, for Windows: `npx uspecsui path/to/spec`. More in [its README](projects/rust/uspecsui/README.md).

## uspecs 2

uspecs 2 is in the branch [`main2`](https://github.com/untillpro/uspecs/tree/main2).
