# uspecs3-devops

The workflows of uspecs 3 on GitHub: the checks of every push and pull request, and the alpha of uspecsui.

- root: `.github/`
- stack: GitHub Actions
- owner: Maxim

## Scope

The release of uspecs 2 is [uspecs2-devops](../uspecs2-devops/uspecs2-devops.md).

```gitignore
!/workflows/release.yml
```

## Components

- Check, `workflows/check.yml`: the skill against its rules, the workspace with its checker, the tests of the skill, and the parser of uspecsui against the checker; delivers nothing
- Alpha, `workflows/uspecsui.yml`: builds uspecsui for Windows and for macOS into the prerelease `uspecsui-alpha`

## Issues

## Uses

- [uspecs3](../uspecs3/uspecs3.md): `uspecs.py`, and the tests of the skill
- [uspecsui](../uspecsui/uspecsui.md): its command line, built by `cargo test` and by `dx`
