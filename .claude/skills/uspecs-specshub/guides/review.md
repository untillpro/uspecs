# Review

Review the work of a [plan](plan.md), its `agentic checks` and its `agentic review`, work done by a prompt, or the change or the pull request of someone else.

- It comes after the tool checks have passed: never check again what the tool has checked
- Let an agent do it that did not write the change, when you can start one, with the change and what to check it against, and not your reasons: who wrote it reads into it what they meant. Else do it as a pass of its own

## Agentic checks

Go through the list that the plan links, line by line: does the change respect this rule or item, there where `apply` says? Write the `result` of each, and mark it.

- Split a long list, 10 to 20 lines for each agent, as one that holds many at once misses some
- Look also at what the change should have touched and did not, e.g. a list of registrations that a new screen is missing from
- Read the text of a rule, not its name alone: `uspecs.py metamodel <Kind>...`, its file in `rules/`, or `uspecs.py rules <path> <rule set>/<ID>...`; of one that is `tool, partly`, check only what the tool does not
- Look at all the specifications together, as a rule can be broken between two, e.g. by a behaviour that both state
- A rule or an item that the change meets, and that the list does not name, gets a line, with its `apply`

With no plan there is no list: select the rules first, `uspecs.py rules <path>`, those whose `when` the diff meets, or may meet; and of a specification the rules of SpecsHub too, `uspecs.py metamodel <Kind>...` for the kinds that the diff writes, those with `checked_by` `agent`, or `tool, partly`; in doubt take the rule, as one that is left out is checked by no one.

## Agentic review

Look at the whole for any other problem, with the skill that the plan names.

- Of the plan itself:
  - What it forgets: compare it with what the specifications say, and with the code as it is now; search for the links to all that it renames, moves, or removes
  - Which rules and items its lists miss, and which stand there for nothing
  - What it does not need, and what is of another hub, which is a plan of its own
  - Its order: can each check pass at its place, with only what stands before it?
- Of code: bugs, and what happens in the cases that nobody thought of
- Of specifications: contradictions, ambiguities, vague words, and gaps; read each item changed next to those that it links, that link it, and that `uspecs.py find` gives for its subject ([BR-32](../rules/BR-32.md))

## What each round looks at

The first round looks at the whole change, each later one at the corrections alone, and at what they can break elsewhere; the tool checks always run on everything. The staging area of git keeps them apart:

1. Look at the change: of a code, all that is not committed; of the specifications, all that differs from the default branch
2. Stage what you have looked at, and only then correct what was found
3. In the next round, look at `git diff`, the corrections, and search for what uses, links, or repeats them; `git add -N <file>` shows a new file there
4. Commit once a round has led to no correction

Of a pull request, a later round looks at the commits pushed since the last one.

## Findings

Who reviews for another agent changes nothing: they report each finding with the file and the line that prove it, the most important first, say what they could not confirm, and leave out what is an open question already. Who wrote the change then checks each, and does one of these:

- Corrects it, or answers it, when it is wrong or not worth a change; with a plan, it has a line in the list of the check loop, with its `result`
- Makes it a question, when only a person can decide it, or when it comes back once it was corrected: of the change, in `questions.md`, or of what one item says, an [open question](../glossary.md#open-question) in that item

### Only the reviewer accepts

A review of a person is accepted by them alone: correct what they find, and ask again; never accept for them, and never remove a review. It is open again once what was reviewed changes.

## The change of someone else

Review it in the same way, and correct nothing. Report each finding with its file, its line, and the rule or the item; then how many rules and items were checked, never "no problem" alone, as a review may miss some.

## Review what was written

A contradiction or a gap often shows only once the items stand side by side, so work that writes many items ends with a review, after the last of them is written and before the work is called done.

- When: after [Create](create.md), after [Transform](transform.md), and after the conversion of a part of a source, always, and after a [project](project.md) written anew; after an [update](product.md) by a prompt, when it wrote or changed items in more than one file; the specifications of a change are reviewed together, by its [plan](plan.md)
- What: every item written or changed, and the items they link, those that link them, and those that `uspecs.py find` gives for their subjects, read by [BR-32](../rules/BR-32.md)
- Each semantic problem found that the sources do not settle is an [open question](../glossary.md#open-question) in its item, or where it is in the file of a project, which has no status, with a proposed answer ([BR-2](../rules/BR-2.md)), and an item that has one is `proposed`, one that was approved before the work too, with those that rest on it ([SpecificationItem-BR-12](../metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question))
- A problem seen while writing is asked at once, and does not wait for the review

Then report both, what was added, and what is still to be settled: how many problems the review found, of each kind, and who answers them, then those that block the most, numbered, each with its proposed answer. Never say "done" alone, nor "there are 7", but "the review found 7", as it may have missed some; when it found none, say that it was done and found none. E.g.:

```text
Added from the PRD: 42 items, 6 use cases, 11 business rules, and 25 requirements, in the contexts ordering and payment. The checker finds no error.

The specification is not ready to build from yet: the review found 7 semantic problems. Each is an open question of its item, which stays proposed until it is settled.

- 2 contradictions, 1 ambiguity, 1 vagueness, 3 gaps
- JaneDoe answers 5, ProductManagement 2

The ones that block the most:

1. BR-4, contradiction: a closed bill never changes, and in UC-7 the manager corrects its tip. Proposed: the tip alone may change
2. UC-3, gap: the guest pays while the waiter adds a dish. Proposed: the payment is refused, and the new total shown
3. R-12, vagueness: the menu opens "fast". Proposed: p95 within 2 seconds

The other 4 are in the open questions of the overview.
```
