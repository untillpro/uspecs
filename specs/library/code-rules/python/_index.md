# Code rule set: python

The scripts in Python, run by uv on any system, and checked by Pyright.

## Rules

| ID   | Name                                                     | Status   | When                                                         | File                     |
| ---- | -------------------------------------------------------- | -------- | ------------------------------------------------------------ | ------------------------ |
| CR-1 | A script with a main declares its metadata               | approved | adding a script, or a dependency to one                      | [scripts.md](scripts.md) |
| CR-2 | All text is UTF-8, explicitly                            | approved | opening a file, running a subprocess, or printing            | [scripts.md](scripts.md) |
| CR-3 | An untyped value is annotated where it enters typed code | approved | parsing JSON or YAML, or writing a script outside `scripts/` | [types.md](types.md)     |
