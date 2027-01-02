# Plan

Implement a [change](change.md): plan its code, have the plan accepted, and do all that it says, up to the merges and the clean-up. How a plan is written is in [Plan](../format/plan.md), with an example of a whole one.

## Before

1. Look for what is open: no idea of the change, no question that the code depends on, and no text of its specifications that the person has not agreed to; else discuss it first, see [Change](change.md#discuss-a-change)
2. When a plan is there already, go on from its first box that is not marked, but for those of `branches`, and of a part that waits for a question; when no box after its section `plan` is marked, nobody has accepted it yet: show it, and ask
3. When the change touches no code, it has no plan: check all its specifications together, as the part `specifications` of a plan says, commit and push them, open a pull request in each hub, merge it once its CI checks and its reviews are passed, and clean up

## Write the plan

1. Find the projects whose code changes, from what the change has updated in the specifications since its branch left the default branch, `git diff --merge-base origin/<default branch>` in the worktree of each hub, with the new files that `git status` shows; write a plan for each hub, in the order in which they are carried out; a hub whose branch an earlier plan has cleaned up gets a new one
2. Fill in the modifications of each code, by component
3. Write the lists of checks, one for all the specifications, and one for each code:
   - The items: `uspecs.py plan related <plan>` lists those linked to what changes; keep those that matter
   - The rules of the Library and of the projects: `uspecs.py rules <path>`
   - The rules of SpecsHub: `uspecs.py metamodel <Kind>...` for the kinds of the items that change, and those of [Rules](../rules/README.md) whose `when` matches; only those with `checked_by` `agent`, or `tool, partly`
   - Each with its `apply`; leave out one for which you can name nothing that changes
4. Add the reviews and the steps that the skills of the team ask for
5. Go through its section `plan`: `uspecs.py plan run <plan> plan`, which checks it and marks its line, until it finds no error, then the agentic review, see [Review](review.md)
6. Show it, and ask the person whether to implement it; when they want a different plan, correct it, check it, and show it again

### A person has it implemented

Write no code by a plan before a person asks for it, which accepts the plan. Then go on by yourself, up to the clean-up. Stop only at an open review of a person, at an open step of the team that you cannot do, at the cap of a loop, or when nothing is left that does not wait for a question; then say what you wait for. When the person tells you to stop the work, leave everything as it is, and say how far the plan is.

## How each part is done

- `branches`: `uspecs.py branch <hub> <branch> <repo>... --change <folder>` in the worktree of the hub, for a repository whose code starts
- `tool checks`: `uspecs.py plan run <plan> <part>` runs them, and marks the line itself when they pass; run it again when you change one of the files before its part is committed
- `agentic checks` and `agentic review`: by [Review](review.md)
- `code`: by [Code](code.md)
- `implemented scenarios`: compare each Scenario with the code and its tests, then flag it, see [Flags](code.md#flags)
- `pull requests`: open them, then wait for the CI checks and the agentic review; correct what they find, or answer it, run the hub checks again, push the correction, and wait for both again
- `step:`: do it where it stands, by the skill that it names, and mark it
- `clean-up`: delete the branches and the worktrees, and the links to them in `.repos/`

Mark each line once it is done, and no line of the tool, or of a person, see [Who marks what](../format/plan.md#who-marks-what).

### The specifications are checked before the code

Check all the specifications that the change updates together, and commit and push what that corrects, before any code is written, so that a contradiction between two of them is found first. Only code that is the checker of these specifications comes before.

### A correction starts the next round

In a check loop, run the tool checks first, then the agentic checks, then the agentic review. When one of the last two leads to a correction, open all boxes of the loop again, those of its list too, raise `round`, and start with the tool checks. A finding that is wrong, or not worth a change, is answered, and starts no round.

### At the cap a person decides

A loop has 3 rounds at most, and the tool checks fail 3 times in a row at most; wait 30 minutes at most for the review of a program, and 60 for the CI checks. Then say what is still open, and ask how to go on. A loop that is started from outside, e.g. as a reviewer wants a change, begins at round 1; a skill of the team can set other caps.

### Commit only what is checked

Commit and push a code only once its modifications and its tests are written, and its check loop has passed. Open the line again when something above it changes.

### A question stops only what depends on it

When something turns out not to be decided, write it into `questions.md`, and into the plan at the part that waits for it; ask it, and go on with what does not depend on it. Build nothing on a guess, and merge nothing while it is open. Once it is answered, correct the specifications and the plan by it.

### A plan that is wrong is corrected first

When another project or component has to change too, correct the plan, go through its section `plan` again, the review for what you changed alone, then go on.

### Merge only what has passed

- Open no pull request before the hub checks have passed; they run everything once more, and trust no box; correct what fails in the part that it is in, and run them again
- One pull request in each repository in which something changes
- Merge it only once its CI checks have passed, and no review of it is open, agentic or of a person; when somebody orders a merge while a review is on its way, tell them so, and they decide
- Merge the code first, and the hub last, so that the hub never says that a Scenario is implemented while its code is not merged
- Bring a branch up to date when the default branch has changed, resolve a conflict yourself, and run the hub checks again
- When you cannot merge, e.g. as you have no right to, say which pull request, why, and what is merged already

### Clean up last, and lose no work

Delete the branches and the worktrees only once every pull request of the plan is merged. Leave one with work that is not merged, e.g. a file not committed, and say what is in it. Which branches are kept is up to the team.

## When it is done

Show what is done, which checks have passed, and which follow-ups are open, and mark the plan in the document of its change.
