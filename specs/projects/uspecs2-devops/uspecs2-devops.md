# uspecs2-devops

The release of uspecs 2, which lives in the branch `main2`: its workflow is on `main` only because GitHub starts a workflow run by hand only from the default branch, and it is run as `gh workflow run release.yml --ref main2`, which runs the `release.yml` and `scripts/release.sh` of `main2`.

- root: `.github/`
- stack: GitHub Actions
- owner: [library/Maxim]

## Scope

The other workflows of `.github/` are [uspecs3-devops](../uspecs3-devops/uspecs3-devops.md).

```gitignore
/workflows/release.yml
```

## Commands

- release: `gh workflow run release.yml --ref main2`

## Components

- Release, `workflows/release.yml`: started by hand on `main2`, runs `scripts/release.sh` of `main2`, which tags the version and opens its pull request with `--base main2`; the same file as on `main2`, kept identical so that the two do not drift apart

## Subsystems

## Issues

[library/Maxim]: ../../library/origins/Maxim.md
