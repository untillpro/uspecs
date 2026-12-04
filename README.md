# uspecs

uspecs is a framework for AI-assisted software engineering: it manages the design of products and of projects, a knowledge base, and issues, through repository-local artifacts and agent workflows.

## uspecs 3

uspecs 3 is built here, on `main`. Its first part is the skill `uspecs-specshub`, which edits and checks specifications in specshub, a typed language for the specifications of products and of the software projects that implement them.

It is the plugin `uspecs3`, and this repository is its marketplace. The plugin has no version: each commit to `main` is a new one, which an update brings.

Claude Code:

```sh
claude plugin marketplace add untillpro/uspecs
claude plugin install uspecs3@uspecs
```

Codex:

```sh
codex plugin marketplace add untillpro/uspecs
codex plugin add uspecs3@uspecs
```

To update: `claude plugin marketplace update uspecs`, then `claude plugin update uspecs3@uspecs`; in Codex, `codex plugin marketplace upgrade`.

## uspecsui

uspecsui, the viewer of specifications, as an alpha, the newest build of `main`, for Windows and for macOS on Apple Silicon. On a Mac in Terminal, and on Windows in Git Bash:

```sh
curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh
```

Then, in a new terminal, on Windows in Git Bash, cmd, or PowerShell, `uspecsui path/to/spec` opens a specification, and `uspecsui path/to/hub` every product of a spec hub; run the line again for the newest build. Its version on npm, for Windows: `npx uspecsui path/to/spec`. More in [its README](projects/rust/uspecsui/README.md).

## uspecs 2

uspecs 2 is in the branch [`main2`](https://github.com/untillpro/uspecs/tree/main2).
