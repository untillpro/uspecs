# Scenario: Scenario of a Feature

A Scenario on the page of its Feature: its chip, which opens its page, its name, its status, and the sign of how far it is implemented; under them what it verifies, when its tags name anything; and its steps.

- upstreams: [Maxim]
- status: approved
- when: the page of a Feature must show one of its Scenarios whole, with what it verifies and its steps
- tag: `win-scenario`
- uses: [`Window/KindTile`], [`Window/ProgressSign`], [`Window/ScenarioSteps`], [`Window/ScenarioVerifies`], [`Window/StatusBadge`]

[Maxim]: ../../../../../origins/Maxim.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
[`Window/ScenarioSteps`]: ScenarioSteps.md
[`Window/ScenarioVerifies`]: ScenarioVerifies.md
[`Window/StatusBadge`]: StatusBadge.md
