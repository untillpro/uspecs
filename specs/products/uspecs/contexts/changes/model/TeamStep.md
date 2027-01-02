# TeamStep: Team step

What a team adds to a plan, e.g. a deployment to the test server after a merge, `step:` in the plan.

- status: approved
- type: ValueObject
- fields:
  - name: string(255), given by the team, e.g. `deploy-to-test`
  - part?: string(255), the part of the plan that it stands after, e.g. `repo:shop-api`; none when it is a section of its own
  - items+: what is to be done
    - title: string(255), e.g. "Deployed to the test server"
    - skill?: string(255), the skill that says how, e.g. `shop-release`; none when a person has put it in by hand
    - what?: text(1000), what to do or to look at
    - done: bool
