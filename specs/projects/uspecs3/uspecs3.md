# uspecs3

The plugin uspecs3 of Claude Code, with every skill it publishes: for now `uspecs-specshub`, the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill.

- root: `./`
- stack: Python, Markdown
- owner: Maxim
- code_rule_sets: neutral, python

## Scope

```gitignore
/.claude/
/.claude-plugin/
/projects/uspecs/
```

## Requires

- uv, `uv`: runs `uspecs.py` and the tests, the version of Python in the header of each script
- Pyright: run by `uspecs.py skill` through `uvx`, its settings in `scripts/pyrightconfig.json`

## Checks

- `uv run .claude/skills/uspecs-specshub/scripts/uspecs.py skill`: the rules of the skill against its checks, the links of its files, and Pyright on its scripts; on `/.claude/skills/`
- `uv run .claude/skills/uspecs-specshub/scripts/uspecs.py .claude/skills/uspecs-specshub/examples/shop`: the example, a workspace that every change of the skill is checked on; on `/.claude/skills/`
- `uv run .claude/skills/uspecs-specshub/scripts/uspecs.py .`: the specifications of this workspace, against the skill as it is now; on `/.claude/skills/`
- `uv run projects/uspecs/tests/test_reserve.py`: `uspecs.py reserve` against bare remotes of its own; on `/.claude/skills/uspecs-specshub/scripts/`, `/projects/uspecs/tests/`

## Components

- MetaModel, `.claude/skills/uspecs-specshub/metamodel/`, `.claude/skills/uspecs-specshub/rules/`: the types of SpecsHub, each a file with its fields and its rules, and the rules across them
- Format, `.claude/skills/uspecs-specshub/format.md`: how a specification is written in files
- Procedures, `.claude/skills/uspecs-specshub/SKILL.md`, `.claude/skills/uspecs-specshub/guides/`: what the agent does to create, change, and check a specification
- Checker, `.claude/skills/uspecs-specshub/scripts/`: `uspecs.py` and its modules; every check names the rule it checks
- Example, `.claude/skills/uspecs-specshub/examples/`: a workspace that every change is checked on
- Plugin, `.claude/.claude-plugin/`, `.claude-plugin/`: the manifest of the plugin and of the marketplace
- Tests, `projects/uspecs/tests/`: `uspecs.py reserve` against bare remotes of their own

## Exposes

- uspecs.py, CLI, `.claude/skills/uspecs-specshub/scripts/uspecs.py`: checks a specification or a workspace, for agents, the CI, and the parity test of uspecsui
- uspecs-specshub, a skill, `.claude/skills/uspecs-specshub/SKILL.md`: edits and applies specifications in SpecsHub
