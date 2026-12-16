# Develop

Change, build, run, test, debug, or review the code of a project that has a specification. It holds whether or not the person names the specification or its rules. `uspecs.py` is run as [Verify](../SKILL.md#verify) says.

## Before the first change or run

1. Find the project: the file `<ID>/<ID>.md`, in a folder that `projects:` of `.specshub/hub.yml` names, e.g. `specs/projects/`, whose `root` holds the code
2. Read it: its `## Commands`, its `## Checks`, the line of the component that the work touches, and the subsystem it is in, if any
3. List the approved code rules that hold for it, a line each, `uspecs.py rules <project>`, and read in full each whose `when` the work meets, `uspecs.py rules <project> <rule set>/<ID>...`, e.g. `security/CR-1`; a run meets rules too, not only a change

## While working

- Apply every rule you read; one that cannot be kept is told to the person before the work goes on
- Build, run, and test with its `## Commands`, never with a command made up for the same purpose
- Keep the change in the paths of its component, or say why it leaves them
- Deliver a use case in slices: one or more of its paths, never spanning another use case
- A change that touches several repositories starts with `uspecs.py branch <hub> <branch>`, then `uspecs.py branch <hub> <branch> <repo>...` in the worktree it makes, the name of the branch given by the person
- The plan of a change that implements Scenarios names them, and its last step is "Flag as implemented: SC-7, SC-8": as soon as the code is written, in every repository that they touch, and its checks pass, with no wait for a commit, a push, or a merge, each gets the tag `@implemented` after its status ([Scenario-BR-8](../metamodel/Scenario.md#scenario-br-8-who-flags-it)); a Scenario still proposed is approved by the same step, without asking, while a use case still proposed is approved first, by whoever decides it. No plan has a step for `@verified`, which quality assurance sets, never the agent
- Before a Scenario is flagged, compare each requirement, path, or grant that it verifies with the code, and with all the Scenarios of it: a behaviour that it states and that no Scenario checks gets one, not flagged until it is built; what the code does otherwise is put right, or the Scenario stays with no flag

## Before it is done

1. Check the change, and how it was run, against the same rules again
2. `uspecs.py run <hub>` passes: the checks of every project that its files touch ([ProjectSpecification-BR-5](../metamodel/ProjectSpecification.md#projectspecification-br-5-its-checks-pass))
3. The specification of the project is current, in the same change, see [Keep it current](project.md#keep-it-current)

## Flags

A Scenario says how far it is by a flag, the tag `@implemented` or `@verified` after its status, and how far a use case and a goal are follows from their Scenarios, so that a reader sees what is built with no scan of the code ([Scenario-BR-7](../metamodel/Scenario.md#scenario-br-7-one-flag-once-it-is-approved)). The order is: the use case approved, its Scenarios written, and approved, or left proposed until they are implemented, then the code, then `@implemented`, and `@verified` later.

`uspecs.py stale <path>`, of a product or a hub, lists the flagged Scenarios that changed since the commit that flagged them, or whose path, requirement, or use case did, with what changed: check each against the code, and take the flag off when the code does not do it; one that holds leaves the list once its flag is taken off and set again, in two commits. It reads the history of git, and changes nothing
