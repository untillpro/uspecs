# FollowUp: Follow-up

What is left to do after the plans of a change, so that it is neither forgotten nor makes them longer, e.g. to tell the restaurants that gift cards are there.

- status: approved
- type: ValueObject
- fields:
  - what: text(1000), e.g. "pictures on gift cards"
  - status: one of `Open`, `Closed`
  - closed_as?: string(255), done, moved to another change, with its ID, or dropped, with the reason, e.g. "moved to shop-151-gift-card-pictures"; none while it is open
