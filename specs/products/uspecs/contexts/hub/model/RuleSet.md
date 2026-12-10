# RuleSet

A set of rules that agents follow, a folder of a file per topic, each topic a heading in the outline of its rules: of the Library, which a product or a project takes by its name, or `default`, which holds for all of its kind; or of a project alone, its own.

- status: approved
- type: Entity
- identity: its kind and its name, within the Library; or its project
- fields:
  - name: string(255), the name of its folder, e.g. `python`, `default`
  - kind: one of `ProductSpec`, `ProjectSpec`, `Code`, its folder `product-spec-rules/`, `project-spec-rules/`, or `code-rules/`
  - owner: [`Library`] | [`Project`]
  - topics*: the files of its rules, in the order of their names
    - name: string(255), the title of its file, e.g. `Scripts`
    - rules*: [`Rule`]
  - takers*: [`Product`] | [`Project`], those it holds for: every one of its kind for `default`, those that name it, or its own project

[`Library`]: Library.md
[`Project`]: Project.md
[`Rule`]: Rule.md
[`Product`]: Product.md
