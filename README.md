# uspecs

uspecs is a framework for AI-assisted software engineering: it manages the design of products and of projects, a knowledge base, and issues, through repository-local artifacts and agent workflows.

## uspecs 3

uspecs 3 is built here, on `main`. Its first part is the skill `uspecs-specshub`, which manages product specifications in the specshub format.

## uspecs 2

uspecs 2, the change workflow `uchange` → `uimpl` → `upr` → `umergepr` → `uarchive`, with its skills and its specifications, goes on in the branch [`main2`](https://github.com/untillpro/uspecs/tree/main2), see its [README](https://github.com/untillpro/uspecs/blob/main2/README.md). Its plugins are installed as before.

Claude Code:

```sh
claude plugin marketplace add uspecs/uspecs-plugins-claude
claude plugin install uspecs@uspecs-plugins-claude
```

Augment Code:

```sh
auggie plugin marketplace add uspecs/uspecs-plugins-augment
auggie plugin install uspecs@uspecs-plugins-augment
```

Codex:

```sh
codex plugin marketplace add uspecs/uspecs-plugins-codex
codex plugin add uspecs@uspecs-plugins-codex
```

A push to `main2` delivers its development build; its release is made by the workflow Release, run on `main2`:

```sh
gh workflow run release.yml --ref main2
```
