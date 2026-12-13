# Scripts

## Rules

### CR-1: A script with a main declares its metadata

A script that has a `main` function starts with the metadata of PEP 723, `requires-python` and its `dependencies`, an empty list when it has none, so that `uv run <script>` runs it with no setup.

- status: approved
- when: adding a script, or a dependency to one
- violation: a new script under `scripts/` that starts with its imports
- fix: the block `# /// script` with `requires-python` and `dependencies` at its top

### CR-2: All text is UTF-8, explicitly

Every file opened, the standard streams, every subprocess, and every transport read and write UTF-8, said in the call, as the default encoding of Windows is not UTF-8.

- status: approved
- when: opening a file, running a subprocess, or printing
- violation: `open(path)` with no `encoding`, or `subprocess.run(..., text=True)` with no `encoding`
- fix: `encoding="utf-8"` in the call, and the standard streams reconfigured to UTF-8 in `main`
