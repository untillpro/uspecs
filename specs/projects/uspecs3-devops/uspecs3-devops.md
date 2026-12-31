# uspecs3-devops

The workflows of uspecs 3 on GitHub: the checks of every push and pull request, the delivery of the plugin to its marketplace, and the alpha of uspecsui.

- root: `.github/`
- stack: GitHub Actions
- owner: [library/Maxim]

## Scope

The release of uspecs 2 is [uspecs2-devops](../uspecs2-devops/uspecs2-devops.md).

```gitignore
!/workflows/release.yml
```

## Components

- Check, `workflows/check.yml`: the skill against its rules, the hub with its checker, the tests of the skill, and the parser of uspecsui against the checker; its cache of Rust saved on main alone, a pull request only reading it; delivers nothing itself: on a push to main, once it passes, its workflow starts Delivery
- Delivery, `scripts/deliver-plugin.sh`: generates the marketplace of the plugin, the repository `uspecs/uspecs3-plugins-alpha`, whole, and pushes it with the secret `USPECS_DELIVERY_TOKEN`; only when the plugin changed, and only from the newest commit of main, so that no late run puts an older plugin over a newer one; the trailer `Source` of each commit there names the one delivered
- Alpha, `workflows/uspecsui.yml`: builds uspecsui for Windows, for macOS, and for Linux, side by side, when its code changes, or the version of SpecsHub in the `SKILL.md` that its build takes it from; then, once all are built, puts them into the prerelease `uspecsui-alpha`, of main only and never of a commit older than its tag, with the commit built in `USPECSUI_COMMIT`, which Check for Updates of the app compares with the tag; the compiled dependencies and the Dioxus CLI cached per platform, by `DX_VERSION`, `Cargo.lock`, and the toolchain, never the code of uspecsui

## Flows

Check and Alpha never call each other: GitHub starts each on its own events, and each runs the tools of the projects it uses; Delivery runs only after Check, for a commit of main that passed it; Check delivers nothing, and Alpha alone writes a release.

```mermaid
flowchart TD
  github[["GitHub"]]:::technology
  check["Check"]
  delivery["Delivery"]
  alpha["Alpha"]
  uspecs3["uspecs3"]
  uspecsui["uspecsui"]
  github -->|a push, a pull request| check
  github -->|a push, a start by hand| alpha
  check -->|uspecs.py, the tests of the skill| uspecs3
  check -->|cargo test, the parity test| uspecsui
  check -->|a push to main that passed| delivery
  delivery -->|reads the skill and the manifests| uspecs3
  delivery -->|a commit to uspecs/uspecs3-plugins-alpha| github
  alpha -->|dx build| uspecsui
  alpha -->|the prerelease uspecsui-alpha| github
  classDef technology fill:#C9E7B7,color:#333
```

> [!WARNING]
> **Q-1**: who releases the npm package `uspecsui`, which the deliverable has as built and released by this project, while no workflow here does, and the README of uspecsui publishes it by hand?
> - owner: [library/Maxim]
> - kind: contradiction
> - severity: medium
> - quote:
>   - [uspecsui](../../deliverables/uspecsui.md): "delivered: the npm package `uspecsui`, for Windows on x64"
>   - [uspecs3-devops](uspecs3-devops.md), Flows: "Check delivers nothing, and Alpha alone writes a release"
> - problem: both hold when the npm package is released: the deliverable is built by this project, its `built_by`, and Alpha, the one workflow here that releases, writes the prerelease of GitHub alone; the README of uspecsui publishes the package by hand
> - proposed: a workflow of this project, started by hand

## Issues

## Uses

- [uspecs3](../uspecs3/uspecs3.md): `uspecs.py`, the tests of the skill, and the plugin, which Delivery delivers
- [uspecsui](../uspecsui/uspecsui.md): its command line, built by `cargo test` and by `dx`

[library/Maxim]: ../../library/origins/Maxim.md
