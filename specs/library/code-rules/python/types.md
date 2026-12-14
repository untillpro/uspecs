# Types

## Rules

### CR-3: An untyped value is annotated where it enters typed code

Pyright in the strict mode of `scripts/pyrightconfig.json`, which `uspecs.py skill` runs, reports a value of an Unknown type, as one from a library without types; it accepts an explicit `Any`, and it reads `scripts/` alone. So where a value of `Any` enters typed code, the result of `json.loads` or of `yaml.safe_load`, its variable or its function has an explicit annotation of the type it is expected to have, and each value is narrowed where it is used; and a file that Pyright does not analyze, e.g. one of `projects/uspecs/tests/`, is annotated as those of `scripts/` are.

- status: approved
- when: parsing JSON or YAML, or writing a script outside `scripts/`
- violation: `data = json.loads(text)` then `data["items"]` used as a list, which Pyright passes with 0 errors
- fix: `data: dict[str, Any] = json.loads(text)`, then `items: list[str] = [str(item) for item in data["items"]]`
