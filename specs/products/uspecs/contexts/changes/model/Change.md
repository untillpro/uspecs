# Change

What the [`ProductTeam`] wants to be different, e.g. that guests pay by gift card, done as a whole in every hub that it touches.

- status: approved
- type: Entity
- identity: its ID, built by [Change-BR-1]
- fields:
  - id: string(255), computed by [Change-BR-1], e.g. `shop-142-gift-cards`; its folder and its branches are named by it
  - name: string(255), given by whoever asks for it, e.g. "Guests pay by gift card"
  - why: text(1000), the problem that it solves, e.g. "Guests ask for it, and today a waiter has to call the manager."
  - outcome: text(1000), what people can do once it is done that they cannot do today, e.g. "A guest pays the bill with a gift card, without calling the manager."
  - output?: text(1000), a very brief outline of what it produces, a line for each main part, e.g. "A gift card as a way to pay, in the shop" and "A service that keeps the balances"; the items and the files are in its plans alone; none until its hubs are found
  - questions*: [`ChangeQuestion`], all of them, also one about a single specification
  - ideas*: [`Idea`]
  - plans*: [`Plan`], in the order in which they are carried out, none until its hubs are found
  - follow_ups*: [`FollowUp`]
  - artifacts*: what the product team asks to have made for it, of any kind, e.g. a research, a comparison, or a report; its plans, its questions, and its ideas are none of them
    - path: string(2000), its file or folder in `artifacts/`, e.g. `artifacts/rsch-gift-card-providers.md`
    - what: string(255), what it is, in a few words, e.g. "the providers of gift cards compared"

## Rules

### Change-BR-1: How its ID is built

Its ID is `<project>-<issue>-<slug>`, unless the team has a rule of its own. `<project>` is the key of the project in the issue tracker, or else the name of the hub that the change starts from. `<issue>` is the number of the issue, or the date, `YYMMDD`, when there is none, with the time, `HHMM`, after it only when that ID is taken already. `<slug>` is a few words of its name, in kebab-case. An ID never changes, also when an issue is created later, as its branches have it.

- status: approved

### Change-BR-2: When it is finished

A change is finished when everything that it changes, specifications and code, is merged into the default branch by pull requests, also when it has no plan, its branches and worktrees are cleaned up, and none of its questions, ideas, and follow-ups is open. It has no status: it is worked on as long as its folder is there, and what happens to the folder of a finished one, or of one that is no longer wanted, e.g. that it is archived or removed, is up to the team.

- status: approved

[`ProductTeam`]: ../../../actors/ProductTeam.md
[Change-BR-1]: #change-br-1-how-its-id-is-built
[`ChangeQuestion`]: ChangeQuestion.md
[`Idea`]: Idea.md
[`Plan`]: Plan.md
[`FollowUp`]: FollowUp.md
