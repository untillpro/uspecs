# Types

## Rules

### CR-3: An untyped value is annotated where it enters typed code

Where a value of an unknown type enters typed code, such as the result of `json.loads`, `yaml.safe_load`, or a call of a library without types, its variable or its function has an explicit annotation, so that Pyright infers no Unknown type.

- status: approved
- when: parsing JSON or YAML, or calling a library without types
- violation: `data = json.loads(text)` then `data["items"]` used as a list
- fix: `data: dict[str, Any] = json.loads(text)`, then each value narrowed or cast where it is used
