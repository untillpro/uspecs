# Change

What the [`ProductTeam`] wants to be different, e.g. that guests pay by gift card, done as a whole in every hub that it touches.

- status: approved
- type: Entity
- identity: its ID, built as [the folder of a change](../../../../../../.claude/skills/uspecs-specshub/format/change.md#folder) says
- fields:
  - id: string(255), built as [the folder of a change](../../../../../../.claude/skills/uspecs-specshub/format/change.md#folder) says, e.g. `shop-142-gift-cards`; its folder and its branches are named by it
  - name: string(255), given by whoever asks for it, e.g. "Guests pay by gift card"
  - hubs+: the hubs that it touches, those that are known when it starts, and each that is found later
    - name: string(255), as its `hub.yml` has it, e.g. `shop`; when two hubs of the change have one name, with that of its repository before it, e.g. `shop-archive-shop`; its plans and its link in `.repos/` have it too
    - url?: string(2000), the web page of its repository, e.g. `https://github.com/example/shop`, by which it is found on every computer, and told from another hub of the same name; none when its repository has no remote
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

[`ProductTeam`]: ../../../actors/ProductTeam.md
[`ChangeQuestion`]: ChangeQuestion.md
[`Idea`]: Idea.md
[`Plan`]: Plan.md
[`FollowUp`]: FollowUp.md
