# Check

Run the [checker](../SKILL.md#verify); it checks the rules with `checked_by: tool`. Then read the specification against every rule with `checked_by: agent` or `tool, partly`: the rules of the elements, in their files in [the MetaModel](../metamodel/README.md), and the rules across the elements, in [rules](../rules/README.md). Load only the rules of the elements that changed: `uspecs.py metamodel` with their kinds prints them, see [What to read](../SKILL.md#what-to-read). By [BR-32](../rules/BR-32.md), read the items against each other too, not each alone: for each behaviour added or changed, or every one when the whole is checked, the items it links, those that link it, and those that `uspecs.py find` gives for its subject. Report each violation in a numbered list, with the file and the qualified ID of the rule, e.g. `uspecs-specshub/ActionStep-BR-1`. For the Journeys, read the State flow of `.overview.md`, and the use cases and channels that no Journey reaches ([UseCase-BR-13](../metamodel/UseCase.md#usecase-br-13-a-journey-in-the-order-of-its-states), [BR-21](../rules/BR-21.md)). For the context map of `.overview.md`, judge whether each Conformist value type belongs in `model/` of the product ([Model-BR-5](../metamodel/Model.md#model-br-5-it-holds-the-types-that-several-contexts-use-and-none-defines)), and whether each pair of mutually dependent contexts is needed ([Context-BR-10](../metamodel/Context.md#context-br-10-a-mutual-dependency-of-two-contexts-is-kept-knowingly-or-dropped)). Note the gaps of the model that the specification works around, or cannot say, in `.coverage.md`, apart from the violations, and read each open gap met in a version older than the skill against the changelog since, see [Gaps of the model](gaps.md); report a critical item first, before the violations, as a failure.

## Review what was written

A contradiction or a gap often shows only once the items stand side by side, so work that writes many items ends with a review, after the last of them is written and before the work is called done.

- When: after [Create](create.md), after [Transform](transform.md), and after the conversion of a part of a source, always, and after a [project](project.md) written anew; after a [change](change.md), when it wrote or changed items in more than one file
- What: every item written or changed, and the items they link, those that link them, and those that `uspecs.py find` gives for their subjects, read by [BR-32](../rules/BR-32.md)
- Who: an agent that did not write them, when one can be started, given the items and the rule, and not the reasons of the writer, who reads into an item what they meant
- Each semantic problem found that the sources do not settle is an [open question](../glossary.md#open-question) in its item, or where it is in the file of a project, which has no status, with a proposed answer ([BR-2](../rules/BR-2.md)), and a new item that has one is `proposed`; an item that was approved before the work keeps its approval for now ([SpecificationItem-BR-12](../metamodel/SpecificationItem.md#specificationitem-br-12-an-approved-item-has-no-open-question))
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
