# Develop

Develop a unit, see [Units](#units): change, build, run, test, debug, or review a ProductSpecification, a ProjectSpecification, or the code of a project, by their rules. How the items of a specification are written, [Change](change.md), [Create](create.md), and [Project](project.md) say; this guide adds the rules, the order of the units, and the review. It holds whether or not the person names the specification or its rules. `uspecs.py` is run as [Verify](../SKILL.md#verify) says.

## Units

A change is made, and reviewed, unit by unit: a [ProductSpecification](../metamodel/ProductSpecification.md), a [ProjectSpecification](../metamodel/ProjectSpecification.md), or the code of a project, the files in its scope ([ProjectSpecification-BR-2](../metamodel/ProjectSpecification.md#projectspecification-br-2-a-file-is-in-one-project-at-most)). Each has its own rules, which `uspecs.py rules` lists, and its own checks: ProductSpecRules, then the checker and [Check](check.md); ProjectSpecRules, then the checker; CodeRules, then the tests of the Scenarios newly flagged and the `## Checks` of the project, by `uspecs.py check-code`. A product comes before its projects, the specification of a project before its code, and the project that provides an interface before the one that uses it; units with nothing between them go at once.

A change of several units has an agent that coordinates: it starts a subagent for each unit, where it can start one, and every subagent of their reviews too, as a subagent may not start its own; and it checks itself what links the units, once they are reviewed: an item of a product and its project, a Scenario flagged and the code that does it, a project and its specification, an interface and its use.

## Before the first change or run

1. Find the unit: the product, a folder that `products:` of `.specshub/hub.yml` names, or one in it, e.g. `specs/products/shop/`; or the project, the file `<ID>/<ID>.md`, in a folder that `projects:` names, e.g. `specs/projects/`, whose `root` holds the code
2. Of the code of a project, read the project: its `## Commands`, its `## Checks`, the line of the component that the work touches, and the subsystem it is in, if any
3. List the approved rules that hold for it, a line each, `uspecs.py rules <path>`, the path of the product or the project, and read in full each whose `when` the work meets, `uspecs.py rules <path> <rule set>/<ID>...`, e.g. `security/CR-1`; a run meets rules too, not only a change

## While working

- Apply every rule you read; one that cannot be kept is told to the person before the work goes on
- Build, run, and test with its `## Commands`, never with a command made up for the same purpose
- Keep the change in the paths of its component, or say why it leaves them
- Implement no item with an [open question](../glossary.md#open-question), whatever its severity, of a use case one of any of its paths included: propose the answer to the person, write their decision into the item, then implement it; never on a guess, nor by leaving the question out ([SpecificationItem-BR-12](../metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question)). It goes back to `proposed`, and each approved item that rests on it with it, which waits too ([SpecificationItem-BR-13](../metamodel/SpecificationItem.md#specificationitem-br-13-it-references-no-item-less-decided-than-itself))
- Deliver a use case in slices: one or more of its paths, never spanning another use case
- A change of several units is made as [Units](#units) says; one of several repositories begins with `uspecs.py branch <hub> <branch>`, then `uspecs.py branch <hub> <branch> <repo>...` in the worktree it makes, the name of the branch given by the person
- A new test that checks a Scenario names it, `test:<product>:SC-<n>`, with a few plain words, e.g. `test:shop:SC-26: the kitchen shows its active tickets`, in its name, or in a comment or a docstring at its start, whichever suits the language ([Scenario-BR-9](../metamodel/Scenario.md#scenario-br-9-a-new-test-that-checks-it-names-it)). Comments with the Given, When, and Then of the Scenario are advised where they help the reader, and may be shortened or merged; an Outline is tested in any way, e.g. by one parametrized test. A Scenario that only a person can check is tagged `@manual`, which the person decides: propose it, never set it on your own
- The plan of a change that implements Scenarios names them, and its last two steps are "Flag as implemented: SC-7, SC-8", then "Check: `uspecs.py check-code <hub>`": as soon as the code and the tests are written, in every repository that they touch, with no wait for a commit, a push, or a merge, each gets the tag `@implemented` after its status ([Scenario-BR-8](../metamodel/Scenario.md#scenario-br-8-whoever-implements-it-flags-it-implemented-and-quality-assurance-verified)); a Scenario still proposed is approved by the same step, without asking, while a use case still proposed is approved first, by whoever decides it. No plan has a step for `@verified`, which quality assurance sets, or the agent when they tell it to, never on its own
- Before a Scenario is flagged, compare each requirement, path, or grant that it verifies with the code, and with all the Scenarios of it: a behaviour that it states and that no Scenario checks gets one, not flagged until it is built; what the code does otherwise is put right, or the Scenario stays with no flag

## Before it is done

1. Check the change, and how it was run, against the rules that its diff meets, as [Review](#review) says, not only those read before it
2. The checks of each unit pass, see [Units](#units): of the code, `uspecs.py check-code <hub>`, once the Scenarios are flagged: a test of each that is newly flagged, then the checks of every project that its files touch; a Scenario with no test gets one, or the repository that has it is mounted, `uspecs.py mount <hub> <repo>`, or its flag is taken off; what else fails is put right; and it runs again ([ProjectSpecification-BR-5](../metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass)); of a specification, the [checker](../SKILL.md#verify), with no `error:` line
3. Of the code of a project, the specification of the project is current, in the same change, see [Keep it current](project.md#keep-it-current)

## Review

A review of a change, one's own before it is done, or a change or a pull request of someone else, checks it against the rules that its diff meets, unit by unit. One agent that holds many rules at once misses some, so the review is split, each part with only its own input in view:

1. Split: the diff by unit, see [Units](#units); each unit is reviewed on its own, as steps 2 to 4 say, after its checks pass
2. Select: one subagent gets the overview, `uspecs.py rules <path>`, the path of the product or the project of the unit, and the diff of the unit, and returns the rules of its kind whose `when` it meets, or may meet; in doubt it takes the rule, as a rule it drops is checked by no one; of the rules of the MetaModel, `uspecs.py metamodel <Kind>...` of the kinds that the diff writes, it returns only those with `checked_by: agent` or `tool, partly`, once the checks of the unit pass, as the checker has checked those with `checked_by: tool`, and an agent that checks them again finds nothing
3. Check: the rules selected, in groups of 10 to 20, by their rule set or their topic, a subagent each; each reads its rules in full, `uspecs.py rules <path> <rule set>/<ID>...`, and checks the diff, and the files that the diff should have changed too, e.g. a list of registrations that a new screen is missing from, a language file with no new key, or the file of a use case whose path a new Scenario takes
4. Report: each finding with its rule, its file, and its line; then how many rules were selected and checked, never "no problem" alone, as a review may miss some

Of one's own change, the findings are fixed, and the fix is reviewed again, its own diff selecting the rules, at most 5 rounds in all; a finding that comes back once fixed, or that the agent holds wrong, is told to the person, and the work waits; findings left after the 5th round are reported, and the change is not done. Of a change of someone else, the review reports only.

An agent that cannot start subagents makes each of them a separate pass.

## Flags

A Scenario says how far it is by a flag, the tag `@implemented` or `@verified` after its status, and how far a use case and a goal are follows from their Scenarios, so that a reader sees what is built with no scan of the code ([Scenario-BR-7](../metamodel/Scenario.md#scenario-br-7-it-has-one-flag-at-most-and-only-while-it-is-approved)). The order is: the use case approved, its Scenarios written, and approved, or left proposed until they are implemented, then the code and its tests, then `@implemented`, then `uspecs.py check-code`, and `@verified` later.

`uspecs.py stale <path>`, of a product or a hub, lists the flagged Scenarios that changed since the commit that flagged them, or whose path, requirement, or use case did, with what changed: check each against the code, and take the flag off when the code does not do it; one that holds leaves the list once its flag is taken off and set again, in two commits. It reads the history of git, and changes nothing
