# uspecs3-devops

The workflows of uspecs 3 on GitHub: the checks of every push and pull request, and the alpha of uspecsui.

- root: `.github/`
- stack: GitHub Actions
- owner: [library/Maxim]

## Scope

The release of uspecs 2 is [uspecs2-devops](../uspecs2-devops/uspecs2-devops.md).

```gitignore
!/workflows/release.yml
```

## Components

- Check, `workflows/check.yml`: the skill against its rules, the hub with its checker, the tests of the skill, and the parser of uspecsui against the checker; delivers nothing
- Alpha, `workflows/uspecsui.yml`: builds uspecsui for Windows and for macOS into the prerelease `uspecsui-alpha`, of main only and never of a commit older than its tag, with the commit built in `USPECSUI_COMMIT`, which Check for Updates of the app compares with the tag

## Flows

Check and Alpha never call each other: GitHub starts each on its own events, and each runs the tools of the projects it uses; Check delivers nothing, and Alpha alone writes a release.

```mermaid
flowchart TD
  github[["GitHub"]]:::technology
  check["Check"]
  alpha["Alpha"]
  uspecs3["uspecs3"]
  uspecsui["uspecsui"]
  github -->|a push, a pull request| check
  github -->|a push, a start by hand| alpha
  check -->|uspecs.py, the tests of the skill| uspecs3
  check -->|cargo test, the parity test| uspecsui
  alpha -->|dx build| uspecsui
  alpha -->|the prerelease uspecsui-alpha| github
  classDef technology fill:#C9E7B7,color:#333
```

> [!WARNING]
> **Q-1**: who releases the npm package `uspecsui`, which the deliverable has as built and released by this project, while no workflow here does, and the README of uspecsui publishes it by hand?
> - owner: [library/Maxim]
> - kind: contradiction
> - severity: medium
> - quote: "Check and Alpha never call each other: GitHub starts each on its own events, and each runs the tools of the projects it uses; Check delivers nothing, and Alpha alone writes a release."
> - problem: the deliverable `uspecsui` has the npm package as built and released by this project, while Alpha writes the prerelease of GitHub alone, and the README of uspecsui publishes the package by hand
> - proposed: a workflow of this project, started by hand

## Issues

## Uses

- [uspecs3](../uspecs3/uspecs3.md): `uspecs.py`, and the tests of the skill
- [uspecsui](../uspecsui/uspecsui.md): its command line, built by `cargo test` and by `dx`

[library/Maxim]: ../../library/origins/Maxim.md
