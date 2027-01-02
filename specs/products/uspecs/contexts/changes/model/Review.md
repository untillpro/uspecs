# Review

What somebody looks at before a change goes on; a person puts it into the plan, or a skill of the team, which says when and where.

- status: approved
- type: ValueObject
- fields:
  - part: string(255), the part of the plan that is reviewed, and that it stands after, e.g. `specifications` or `repo:shop-api`
  - reviewer: string(255), a person or a role, e.g. "the analyst"; what a program reviews is an [`AgenticReview`]
  - what?: text(1000), what is to be reviewed, e.g. "`shop:UC-4` and `shop:SC-26`"; none when it is the whole part
  - result: one of `Open`, `Accepted`: `Open` until the reviewer accepts, and again once what was reviewed is changed

## Rules

### Review-BR-1: Only the reviewer accepts it

A coding agent corrects what the reviewer finds, and asks again; it never accepts for the reviewer, as it would accept its own work, and never removes a review.

- status: approved

[`AgenticReview`]: AgenticReview.md
