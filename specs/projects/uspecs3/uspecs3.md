# uspecs3

The plugin `specshub-alpha` of Claude Code and Codex, with the skill it publishes, `uspecs-specshub`: the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill.

- root: `./`
- stack: Python, Markdown
- owner: [library/Maxim]
- code_rule_sets: python

## Scope

```gitignore
/.claude/
/projects/uspecs/
```

## Requires

- uv, `uv`: runs `uspecs.py` and the tests, the version of Python in the header of each script
- Git, `git`: read and written by `uspecs.py`, the files tracked, the changes, the clones of the hub, and the IDs reserved
- Pyright: run by `uspecs.py skill` through `uvx`, its settings in `scripts/pyrightconfig.json`

## Checks

- `uv run .claude/skills/uspecs-specshub/scripts/uspecs.py skill`: the rules of the skill against its checks, the links of its files, and Pyright on its scripts; on `/.claude/skills/`
- `uv run .claude/skills/uspecs-specshub/scripts/uspecs.py .claude/skills/uspecs-specshub/examples/shop`: the example, a hub that every change of the skill is checked on; on `/.claude/skills/`
- `uv run .claude/skills/uspecs-specshub/scripts/uspecs.py .`: the specifications of this hub, against the skill as it is now; on `/.claude/skills/`
- `uv run projects/uspecs/tests/test_reserve.py`: `uspecs.py reserve` against bare remotes of its own; on `/.claude/skills/uspecs-specshub/scripts/`, `/projects/uspecs/tests/`
- `uv run projects/uspecs/tests/test_datalog.py`: the Datalog engine of the checker, and the `datalog` blocks of the skill; on `/.claude/skills/uspecs-specshub/scripts/`, `/.claude/skills/uspecs-specshub/metamodel/`, `/.claude/skills/uspecs-specshub/rules/`, `/projects/uspecs/tests/`
- `uv run projects/uspecs/tests/test_progress.py`: the `progress` that an item writes itself, on copies of the example: where it is taken and refused, that it counts as verified, and `uspecs.py stale`; on `/.claude/skills/uspecs-specshub/scripts/`, `/.claude/skills/uspecs-specshub/metamodel/`, `/.claude/skills/uspecs-specshub/rules/`, `/.claude/skills/uspecs-specshub/examples/`, `/projects/uspecs/tests/`
- `uv run projects/uspecs/tests/test_questions.py`: the quotes of an open question, on copies of the example: the two statements of a contradiction, each after its link, a quote not found in its own question, a quote of an origin or of no item, a quote that links a deliverable, and a `// TODO` in `deliverables.md`; on `/.claude/skills/uspecs-specshub/scripts/`, `/.claude/skills/uspecs-specshub/examples/`, `/projects/uspecs/tests/`
- `uv run projects/uspecs/tests/test_identifiers.py`: the identifiers in the text, on copies of the example: an item written bare, a part of a source with no source, and an ID that names no item; on `/.claude/skills/uspecs-specshub/scripts/`, `/.claude/skills/uspecs-specshub/examples/`, `/projects/uspecs/tests/`
- `uv run projects/uspecs/tests/test_scenario_tests.py`: the tests of the Scenarios newly implemented, on copies of the example with repositories of their own: found, missing, in a repository that is not there, by hand, moved, and with no base; on `/.claude/skills/uspecs-specshub/scripts/`, `/.claude/skills/uspecs-specshub/examples/`, `/projects/uspecs/tests/`

## Components

- MetaModel, `.claude/skills/uspecs-specshub/metamodel/`, `.claude/skills/uspecs-specshub/rules/`, `.claude/skills/uspecs-specshub/_suppl/`: the types of SpecsHub, each a file with its fields and its rules, and the rules across them; in `_suppl/`, for people alone, as `SKILL.md` does not link it, the MetaModel next to the industry and the sources it draws on
- Format, `.claude/skills/uspecs-specshub/format.md`, `.claude/skills/uspecs-specshub/format/`, `.claude/skills/uspecs-specshub/glossary.md`, `.claude/skills/uspecs-specshub/CHANGELOG.md`: how a specification is written in files, the terms it does not define, and the versions of the format, each with what a specification has to do
- Procedures, `.claude/skills/uspecs-specshub/SKILL.md`, `.claude/skills/uspecs-specshub/guides/`: what the agent does to create, change, and check a specification
- Example, `.claude/skills/uspecs-specshub/examples/`: a hub that every change is checked on
- Plugin, `projects/uspecs/plugin/`: the marketplace `uspecs3-plugins-alpha` as it is delivered, but the skill and the license: its manifest, that of the plugin, and its README
- Tests, `projects/uspecs/tests/`: `uspecs.py reserve` against bare remotes of their own, the Datalog engine and the `datalog` blocks of the skill, and, on copies of the example, the `progress` that an item writes itself, the quotes of an open question, the identifiers in the text, and the tests of the Scenarios newly implemented

## Subsystems

- [Checker](subsystems/checker.md), `.claude/skills/uspecs-specshub/scripts/`: `uspecs.py` and its modules, which check, fix, and query specifications; every check names the rule it checks

## Flows

Only the Checker and the Tests run: every other part is files that the agent follows and the Checker reads, so an arrow to one of them is a read; the Checker is reached only by running `uspecs.py`, and nothing calls the Example.

```mermaid
flowchart TD
  agent(["Agent"])
  plugin["Plugin"]
  procedures["Procedures"]
  format["Format"]
  metamodel["MetaModel"]
  checker["Checker"]
  example["Example"]
  tests["Tests"]
  git[["git"]]:::technology
  pyright[["Pyright"]]:::technology
  agent -->|installs, by the marketplace| plugin
  plugin -->|the skill, copied next to its manifest when it is delivered| procedures
  agent -->|reads, then the Format and the MetaModel they link| procedures
  agent -->|commands, a specification| checker
  checker -->|reads types, rules; writes _suppl/metamodel.md| metamodel
  checker -->|reads, for uspecs.py metamodel| format
  checker -->|reads, in the checks of the skill| example
  tests -->|uspecs.py reserve, against bare remotes| checker
  checker -->|ls-files, diff, clone, ...| git
  checker -->|--outputjson, by uvx| pyright
  classDef technology fill:#C9E7B7,color:#333
```

## Exposes

- uspecs.py, CLI, `.claude/skills/uspecs-specshub/scripts/uspecs.py`: checks a specification or a hub, for agents, the CI, and the parity test of uspecsui
- uspecs-specshub, a skill, `.claude/skills/uspecs-specshub/SKILL.md`: edits and applies specifications in SpecsHub

[library/Maxim]: ../../library/origins/Maxim.md
