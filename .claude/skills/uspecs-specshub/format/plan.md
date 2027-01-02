# Format: Plan

How a plan is written. A plan says what a [change](change.md) does to the code of the projects of one hub, and how the specifications and that code are checked and merged; its boxes show how far the work is, so that another agent can go on with it. The specifications are updated before it, so it does not list what changes in them: git shows it. See the [format](../format.md) for the other parts.

## Files

- `plan-<slug>.md`, in the folder of its change, which links it under Plans; a change of the code of several hubs has a plan for each, and a hub may have several, one after the other
- Its lists of agentic checks, beside it, which would clutter it: `plan-<slug>-checks-specifications.md`, and `plan-<slug>-checks-code-<project>.md` for each code

## The plan

`plan-shop.md`:

```markdown
# Pay the bill by gift card

The app takes a gift card, and the bill shows what is left on it.

- hub: shop

## branches

- [x] repo:shop, the hub: `shop-142-gift-cards`
- [ ] repo:shop-api: `shop-142-gift-cards`

## plan

### plan / check loop

- round: 2 of 3

#### plan / check loop / tool checks

- [x] Tool checks
  - result: 0 errors, by uspecs, for 71c0d9ae

#### plan / check loop / agentic review

- [x] skill:code-review
  - apply: what the plan forgets, what it does not need, and whether its order is right
  - result: 1 finding, 1 fixed

## specifications

### specifications / check loop

- round: 1 of 3

#### specifications / check loop / tool checks

- [ ] Tool checks

#### specifications / check loop / agentic checks

- [ ] Agentic checks: [the list](plan-shop-checks-specifications.md)

#### specifications / check loop / agentic review

- [ ] skill:code-review
  - apply: contradictions, gaps, and cases that nobody thought of, in all the specifications of the change together

### specifications / commit

- [ ] Committed and pushed

## code

### code:shop-api

#### code:shop-api / modifications

- [ ] `UPDATED` component:CardReader
  - spec_path: subsystems/payments.md
  - what: reads gift cards too
- [ ] `NEW` component:GiftCards
  - spec_path: subsystems/payments.md
  - what:
    - The balance
    - Its tests
- [ ] `UPDATED` file:go.mod
  - what: the library that reads the cards

#### code:shop-api / check loop

- round: 1 of 3

##### code:shop-api / check loop / tool checks

- [ ] Tool checks

##### code:shop-api / check loop / agentic checks

- [ ] Agentic checks: [the list](plan-shop-checks-code-shop-api.md)

##### code:shop-api / check loop / agentic review

- [ ] skill:code-review
  - apply: all the changes of the code of shop-api

#### code:shop-api / commit

- [ ] Committed and pushed

## implemented scenarios

- [ ] scenario:shop:SC-26
  - name: The guest pays by gift card

### implemented scenarios / commit

- [ ] Committed and pushed

## hub checks

- round: 1 of 3

- [ ] Tool checks

## pull requests

### repo:shop-api

#### repo:shop-api / pull request

- [ ] Opened

#### repo:shop-api / check loop

- round: 1 of 3

##### repo:shop-api / check loop / ci checks

- [ ] CI checks

##### repo:shop-api / check loop / agentic review

- [ ] Agentic review

#### repo:shop-api / merge

- [ ] Merged

### repo:shop, the hub, last

<the same parts>

## clean-up

- [ ] repo:shop-api: `shop-142-gift-cards`
- [ ] repo:shop, the hub, last: `shop-142-gift-cards`
```

### Its form

- The title is the name of the plan, a sentence or two under it say what will be different, and `hub` names its hub
- Its sections are these, in the order of the work; one with nothing in it is left out. Only code that is the checker of these specifications stands before `specifications`, as the checker refuses what it does not know yet
- What has a name has its type in front, with a colon and no space: `code:shop-api`, the code of that project, `repo:shop-api`, `component:GiftCards`, `scenario:shop:SC-26`
- The heading of a part names the section or the subsection that it is in, e.g. `code:shop-api / commit`, so that one sees where one is in a long plan
- Only what somebody marks has a box; a section is done once all its boxes are marked
- Each sub-bullet has a name, e.g. `what`, `apply`, or `result`, and the checker knows them all; a text that says two things or more is a list under it, with no boxes

### Its sections

- `branches`: a line per repository, with the branch, named by the ID of the change; the hub first, always there, as it is made when the change starts; that of a code repository is marked once its code starts
- `plan`: the check loop of the plan itself, with no agentic checks
- `specifications`: the check loop of all the specifications that differ from the default branch, together, and the commit of what it corrects; left out when none differs
- `code`: a subsection per project whose code changes, one that provides an interface before those that use it
  - `modifications`: a line per component, and per file that belongs to none, `file:`, with its impact, `NEW`, `UPDATED`, `MOVED`, or `REMOVED`
    - `spec_path`: of a component, the file of the specification of the project that describes it; a file has none
    - `what`: what changes; of what is moved, where it was, and of what is removed, what replaces it; none when the name says it all
  - `check loop`, and `commit`
- `implemented scenarios`: a line per Scenario that the plan implements, marked once it has its flag `@implemented`, and the commit of the flags
- `hub checks`: the tool checks of every part once more, and those that only the hub as a whole has
- `pull requests`: a subsection per repository in which something changes, in the order of the merges, the hub last; under "Opened" stands its `pull_request_url`; `ci checks` and `agentic review` are left out where a rule of the project, or of the team for the hub, says that there is none
- `clean-up`: a line per repository, the hub last

### Groups

A list of modifications or of checks from about 10 lines on is cut into groups, each under a header one level below that of its list, with a simple name, e.g. "Payments". A group is logical, its lines about one thing, and has no box. All lines are in a group then. Groups of modifications stand in the order of the work.

## The lists of checks

`plan-shop-checks-code-shop-api.md`:

```markdown
# Checks of the code of shop-api

Of the plan [Pay the bill by gift card](plan-shop.md).

## agentic checks

- [x] use-case:shop:UC-4
  - name: Pay the bill
  - spec_path: contexts/payment/uc/UC-4.md
  - apply: the payment does what the use case says, also when the balance is too low
  - result: holds
- [ ] code-rule:security/CR-1
  - name: No secret in a log
  - spec_path: library/code-rules/security/CR-1.md
  - apply: the code of a gift card, in `GiftCards`

## agentic review

- [x] The balance can go below zero when two bills are paid at once
  - result: fixed, the card is locked while it is charged
```

- `agentic checks`: a line per rule, and per item that the change has to respect, each once
  - Its type is the name of its element in kebab-case, and its ID has its product or its project before it, e.g. `use-case:shop:UC-4`; a rule of SpecsHub is a `specshub-rule`, e.g. `specshub-rule:BR-7`, and has no `spec_path`
  - `apply`, always there: what in the change brings it in, and what to look at there; never an empty phrase, e.g. "all that changes"
  - `result`: "holds", or what was wrong and how it was corrected
- `agentic review`: a line per finding, once there is one, with `result`, how it was corrected, or the answer to it
- The line of the list in the plan is marked once every box of the list is, with the count as its `result`, e.g. "17 checked, 1 problem, 1 fixed"

## Who marks what

- "Tool checks": the tool alone, when it has run and found no error, with a code of the files that it checked in the `result`; so a box marked by hand is found, and a file changed after its check too. Or a person who takes it as it is, e.g. "accepted by Jane, the test server is down"
- "Reviewed by": the person whom it names
- Everything else: the agent, once it is done; "CI checks" with what it read at the pull request, e.g. "4 of 4 passed"
- What a person marks, the agent writes for them only when they tell it to

## What can be added

Each stands in a section of its own, right after the part that it is about, and is named after it.

```markdown
#### code:shop-api / questions

- [ ] [Question 2](questions.md): Can a gift card pay a tip?

#### repo:shop-api / review

- [ ] Reviewed by an engineer
  - what: how the card is locked

#### repo:shop-api / step:deploy-to-test

- [ ] Deployed to the test server
  - skill: shop-release
  - what: the payment works there with a gift card
```

- `questions`: a line per question of the change that came up during the work and that this part waits for, by its number, marked once it is answered; what it proposes, and its answer, are in [questions.md](change.md#questions) alone. This part, and what depends on it, waits; the rest of the plan goes on, but nothing is merged while it is open
- `review`: a review of a person, put in by a person or by a skill of the team; `what` when it is not the whole part; nothing after it is done while it is open
- `step:<name>`: a step of the team, whose name it makes up; `skill`, the skill that says how, none when a person has put it in by hand; nothing after it is done while it is open. A team adds steps, and removes or renames no section
