# Code

How the code of a project is written, built, run, tested, or debugged, by a [plan](plan.md), by a prompt, or on its own. The code rules of the project and its commands are binding, whether or not the person names them.

## Before

1. Find the project: the file `<ID>/<ID>.md`, in a folder that `projects:` of `.specshub/hub.yml` names, e.g. `specs/projects/`, whose `root` holds the code
2. Read its `## Commands`, its `## Checks`, the component that the work touches, and the subsystem it is in
3. List its rules, `uspecs.py rules <path of the project>`, and read in full each whose `when` the work meets, `uspecs.py rules <path> <rule set>/<ID>...`, e.g. `security/CR-1`; a run meets rules too, not only a change

## While working

- Build, run, and test with its commands, never with one made up for the same purpose
- Stay in the paths of the component that the work is about, or say why you leave them; with a plan, correct it first
- Implement no item with an [open question](../glossary.md#open-question), whatever its severity, nor a use case one of whose paths has one ([SpecificationItem-BR-12](../metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question)): propose the answer, and write the decision into the item first
- Implement a use case in slices, one or more of its paths, never across two use cases
- A rule that cannot be kept is told to the person before the work goes on; in a change, it is a question of the change
- Keep the specification of the project true, in the same change, see [Keep it current](project.md#keep-it-current)

## Tests

- A new test that checks a Scenario names it, `test:<product>:SC-<n>`, with a few plain words, e.g. `test:shop:SC-26: the guest pays by gift card`, in its name, or in a comment or a docstring at its start, whichever suits the language ([Scenario-BR-9](../metamodel/Scenario.md#scenario-br-9-a-new-test-that-checks-it-names-it)). Comments with its Given, When, and Then are advised where they help the reader; an Outline is tested in any way, e.g. by one parametrized test
- A Scenario that only a person can check is tagged `@manual`, which the person decides: propose it, never set it on your own
- A behaviour that the use case states, and that no Scenario checks, gets a Scenario

## Flags

A Scenario says how far it is by a flag, the tag `@implemented` or `@verified` after its status, so that a reader sees what is built with no scan of the code ([Scenario-BR-7](../metamodel/Scenario.md#scenario-br-7-it-has-one-flag-at-most-and-only-while-it-is-approved)).

- `@implemented`: as soon as the code that it needs, of every project, and its tests are written, and compared with what the Scenario and its use case say; with no wait for a commit, a push, or a merge ([Scenario-BR-8](../metamodel/Scenario.md#scenario-br-8-whoever-implements-it-flags-it-implemented-and-quality-assurance-verified)). One that is implemented in part gets none. A Scenario still proposed is approved by the same step; a use case still proposed is approved first, by whoever decides it
- `@verified` is of quality assurance; set it only when they tell you to
- `uspecs.py stale <path>` lists the flagged Scenarios that changed since the commit that flagged them, or whose path, requirement, or use case did: check each against the code, and take the flag off when the code does not do it; one that holds leaves the list once its flag is taken off and set again, in two commits

## Before it is done

With a plan, its parts say so; else:

1. `uspecs.py check-code <hub>`, once the Scenarios are flagged: a test of each that is newly flagged, then the checks of every project that the change touches ([ProjectSpecification-BR-5](../metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass)). A Scenario with no test gets one, or the repository that has it is mounted, `uspecs.py mount <hub> <repo>`, or its flag is taken off; correct what fails, and run it again
2. Check the change against the rules that it meets, also those that you did not expect before it, see [Review](review.md)
