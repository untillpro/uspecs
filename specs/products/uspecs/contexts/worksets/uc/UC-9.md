# UC-9: Star an item

The analyst stars an item, or a group, to keep it at hand.

- upstreams:
  - [R-10]
  - [USPECSUI]
    - part: README.md, Stars
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a specification
- success_guarantee: [`Starred`] holds the item or the group, or no longer holds it
- minimal_guarantee: The other stars of the hub stay

## main

1. [`Analyst`] stars an [`Item`], a [`Group`], a [`Product`], a deliverable, a [`Repository`], whole, a project, a rule set, a rule, or a component of a design system of the Library, by the star of its row, of the head of its group, or of its page, or a section of the hub whole, Products, the Library, Deliverables, or Projects, by the star of its head; a placeholder of the Library has no star, and nor has a part of a project, its Architecture, a component of a project, a subsystem, a folder, or a file, as the project alone has one
2. System adds it to [`Starred`], or takes it out when it is starred
   - outcomes: [`Starred`].(items, groups, others)

- ending: success

## 1a. The analyst turns Starred only on, or off

1. System shows in the tree only what is [`Starred`], in every section of the hub, a group whole, with the sections and the groups that hold it, open, and closes the [`Workset`] shown, if any, so that one of the two is on at a time; or the whole tree again
   - outcomes: [`Starred`].only, [`Workset`].shown

- ending: success

[R-10]: ../../../normative/R-10.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Starred`]: ../model/Starred.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Product`]: ../../hub/model/Product.md
[`Repository`]: ../../hub/model/Repository.md
[`Workset`]: ../model/Workset.md
