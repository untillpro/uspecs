# UC-9: Star an item

The analyst stars an item, or a group, to keep it at hand.

- upstreams:
  - [G-3]
  - [USPECSUI]
    - part: README.md, Stars
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a specification
- success_guarantee: [`Starred`] holds the item or the group, or no longer holds it
- minimal_guarantee: The stars of the other products stay

## main

1. [`Analyst`] stars an [`Item`], a [`Group`], or a [`Product`], by the star of its row, of the head of its group, or of its page
2. System adds it to [`Starred`], or takes it out when it is starred
   - outcomes: [`Starred`].(items, groups)

- ending: success

## 1a. The analyst turns Starred only on, or off

1. System shows in the tree only what is [`Starred`], a group whole, with the groups that hold it, open; or the whole tree again
   - outcomes: [`Starred`].only

- ending: success

[G-3]: ../../../goals/G-3.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Starred`]: ../model/Starred.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Product`]: ../../hub/model/Product.md
