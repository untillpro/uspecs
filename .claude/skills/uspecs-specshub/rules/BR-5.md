# BR-5: Approved items are covered

Every approved ProductRequirement, UCRequirement, and EntityGrant, every approved ChannelGrant with a `when`, and every Path of an approved use case that is not a Journey, gets at least one VerificationCase directly downstream. An item is approved first, and its Scenarios and Reviews are written then, so one that is missing is still to do, and no error; a proposed item may have one, and a deferred or rejected one has none.

- checked_by: tool
- when: approving an item, or adding Scenarios and Reviews
- violation: UC-12 approved, and no Scenario tagged `@UC-12-3a`
- fix: a Scenario tagged `@UC-12-3a`, which the tool lists as a `todo:` until then
