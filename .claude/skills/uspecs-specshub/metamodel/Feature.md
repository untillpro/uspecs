# Feature

A Gherkin `.feature` file: its `Feature:` line, and its [Scenarios](Scenario.md). It is an item of a `verification/` folder, a `Grouped<Feature>` of a [Context](Context.md), or a `Grouped<Feature | Review>` of the [ProductSpecification](ProductSpecification.md), so that the Features are grouped as the other items are; it is neither a SpecificationItem nor traced, and its Scenarios are.

## Fields

| Field                  | Written | Meaning                                                                  |
| ---------------------- | ------- | ------------------------------------------------------------------------ |
| `name`                 | title   | The text after `Feature:`, e.g. `Order to the open tab`                  |
| `scenarios: Scenario+` | body    | Its Scenarios, each tagged with its ID, its status, and its upstreams    |

A row of the README of its folder links it by its file name, with its name, e.g. `| [UC-TAB-1.feature](UC-TAB-1.feature) | Order to the open tab |`.
