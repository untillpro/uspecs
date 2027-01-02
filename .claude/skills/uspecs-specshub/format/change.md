# Format: Change

How the folder of a change and its documents are written. A change is something that a team wants to be different and that is larger than a prompt, e.g. "Guests pay by gift card"; work by a prompt has no folder. See the [format](../format.md) for the other parts.

## Folder

The folder of a change has its ID as its name:

```text
.changes/
  shop-142-gift-cards/
    _change.md            the change, the index of its folder
    questions.md          its questions, with their answers
    ideas.md              the ideas of the team, as they come
    plan-bank.md          its plans, one document each
    plan-shop.md
    artifacts/            what the team asked to have made, of any kind
      rsch-gift-card-providers.md
    examples/             what the questions show
      1-bill-with-gift-card.md
    .repos/               links to its worktrees, not in git
      bank/
      shop/
```

- It is in `.changes/` of the working folder, the one that is open in the editor, or that the agent was started in, unless a rule of the team names another place; there is one folder, however many hubs the change touches
- Its ID is `<project>-<issue>-<slug>`, unless a rule of the team says otherwise; it never changes, as the branches of the change have it too
  - `<project>`: the key of the project in the issue tracker, or else the name of the hub that the change starts from
  - `<issue>`: the number of the issue, or else the date, `YYMMDD`, with the time, `HHMM`, after it only when that ID is taken, e.g. `shop-270102-gift-cards`, `shop-270102-1430-gift-cards`
  - `<slug>`: a few words of its name, in kebab-case
- `_change.md` is always there; every other file and folder is made when there is something to write in it
- Every document is reached from `_change.md`: it links the questions, the ideas, the artifacts, and the plans; an example is linked by its question
- Git keeps the folder, but not its `.repos/`, which only links to worktrees on one computer; a `.gitignore` with `.*/` ignores both, and needs `!.changes/`

## The change

`_change.md`:

```markdown
# Guests pay by gift card

- id: shop-142-gift-cards
- hubs:
  - shop: https://github.com/example/shop
  - bank: https://github.com/example/bank

## Why

Guests ask for it, and today a waiter has to call the manager.

## Outcome

A guest pays the bill with a gift card, without calling the manager.

## Output

- A gift card as a way to pay, in the shop
- A service that keeps the balances, at the bank

## Contents

- [Questions](questions.md)
- [Ideas](ideas.md)
- Artifacts
  - [The providers of gift cards compared](artifacts/rsch-gift-card-providers.md)

## Plans

- [x] [The balances of gift cards](plan-bank.md)
  - hub: bank
- [ ] [Pay the bill by gift card](plan-shop.md)
  - hub: shop

## Follow-ups

- [ ] The restaurants are told that gift cards are there
- [x] Pictures on gift cards
  - closed as: moved to shop-151-gift-card-pictures
```

- `hubs`: each hub that it touches, by the `name` of its `hub.yml`, with the web page of its repository, so that it is found on every computer; when two of them have one name, each has that of its repository before it, e.g. `shop-archive-shop`; the plans, and the links in `.repos/`, name it in the same way; those that are known from the start, and each that is found later
- Why, the problem that it solves, and Outcome, what people can do once it is done that they cannot do today, are there from the start, a sentence or two each
- Output, once it is known: what it produces, a line for each main part; no items and no files, which git and the plans show
- Contents: the questions, the ideas, and under Artifacts each file or folder of `artifacts/`, with what it is as the text of its link; no count of what is open, which would soon be wrong
- Plans: in the order in which they are carried out, each with its `hub`; a box is marked once its plan is merged and cleaned up; a change with no code has none
- Follow-ups, the last section: what is left to do after the change; each is closed once it is done, moved to another change, or dropped, and `closed as` says which
- It has no status: its boxes show how far it is
- A team may add sections of its own

## Questions

`questions.md`:

```markdown
# Questions: Guests pay by gift card

## The card

- [x] **1.** Can a gift card be used more than once?
  - example: [a bill paid with a gift card](examples/1-bill-with-gift-card.md)
  - solution: yes, what is left stays on the card
    - gain: the guest loses no money
    - cost: a balance has to be kept for each card
  - alternative: no, what is left is lost
    - gain: no balances to keep
    - cost: guests complain, and buy fewer cards

## Payment

- [ ] **2.** Can a gift card pay a tip?
  - solution: no, only the bill
    - gain: simple to build and to explain
    - cost: the guest pays the tip another way
  - alternative: yes, a tip too
    - gain: one payment for all
    - cost: the tip has to be paid out to the waiter
```

- It has all the questions of the change, those of its plans too, numbered through the whole document, whatever their group, so that a person answers by number, e.g. "2 yes", which takes the solution; a number is never used again
- Groups are optional, sections with a simple name; without them, the questions stand right under the title
- The box is the status: `[ ]` is open, its `solution` what the agent proposes, and `[x]` is answered, its `solution` what a person has decided
- Each has one `solution`, and one `alternative` or more, each with one `gain` and one `cost`, of about ten words: what happens to people or to the work, e.g. "the guest pays the tip another way", no judgement, e.g. "less flexible"
- An alternative that a person takes changes places with the solution
- An `example` is a file or a folder of `examples/`, named by the number of its question

## Ideas

`ideas.md`:

```markdown
# Ideas: Guests pay by gift card

## [x] A gift card as a present

- closed as: follow-up, pictures on gift cards

With a nice picture, and a name on it. People buy them before Christmas most of all.

## [ ] Buy a card at the table

The waiter could sell it with the bill. Then the guest does not go to the bar.
```

- Each idea is a section, its box and its title in the heading, and under it any text, lists, or pictures, in the words of the team
- `[ ]` is open, and so is a heading with no box, so that an idea is written quickly; the agent adds the box
- `[x]` is closed, with `closed as` under the heading: a part of the change, a question, a follow-up, or dropped, with the reason
- It is named by its title, never linked, as the link of a heading changes with its box
