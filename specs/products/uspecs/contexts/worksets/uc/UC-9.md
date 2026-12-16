# UC-9: Star an item

The analyst stars an item, or a group, to keep it at hand. // TODO([Maxim]): ambiguity: with a workset shown, does Starred only show what is in both, or close the workset, as showing a workset turns Starred only off ([UC-10])? Proposed: it closes the workset, so that one of the two is on at a time // TODO([Maxim]): gap: has a part of a project, its Architecture, a component, or a subsystem, a star? Proposed: no, as its folders and files have none

- upstreams:
  - [G-3]
  - [USPECSUI]
    - part: README.md, Stars
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a specification
- success_guarantee: [`Starred`] holds the item or the group, or no longer holds it
- minimal_guarantee: The other stars of the hub stay

## main

1. [`Analyst`] stars an [`Item`], a [`Group`], a [`Product`], a deliverable, a project, a rule set, or a rule, by the star of its row, of the head of its group, or of its page, or a section of the hub whole, Products, the Library, Deliverables, or Projects, by the star of its head; a placeholder of the Library has no star
2. System adds it to [`Starred`], or takes it out when it is starred
   - outcomes: [`Starred`].(items, groups, others)

- ending: success

## 1a. The analyst turns Starred only on, or off

1. System shows in the tree only what is [`Starred`], in every section of the hub, a group whole, with the sections and the groups that hold it, open; or the whole tree again
   - outcomes: [`Starred`].only

- ending: success

[Maxim]: ../../../origins/Maxim.md
[UC-10]: UC-10.md
[G-3]: ../../../goals/G-3.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Starred`]: ../model/Starred.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Product`]: ../../hub/model/Product.md
