# uspecs 3 plugins, alpha

The marketplace of the plugins of [uspecs 3](https://github.com/untillpro/uspecs), for Claude Code and Codex: every change of a plugin that passes its checks.

This repository is generated from [untillpro/uspecs](https://github.com/untillpro/uspecs), and a change made here is lost with the next delivery: report a problem, or propose a change, there. Each commit names, as its `Source`, the commit that it was made from.

- `specshub-alpha`: the skill `uspecs-specshub`, which writes, checks, and applies specifications in SpecsHub, a typed language for the specifications of products and of the software projects that implement them. It needs [uv](https://docs.astral.sh/uv/) and git

## Install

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

## Update

Claude Code:

```sh
claude plugin marketplace update uspecs3-plugins-alpha
claude plugin update specshub-alpha@uspecs3-plugins-alpha
```

Codex:

```sh
codex plugin marketplace upgrade uspecs3-plugins-alpha
```
