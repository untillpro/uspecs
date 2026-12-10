# UC-5: Search the hub

The analyst finds what the hub holds by its names or by its text, in place in the tree: the items of every product, and the deliverables, the projects, the rule sets, the rules, and the design systems.

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, The search
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a specification
- success_guarantee: The [`Tree`] shows what matches in every section of the hub, in place
- minimal_guarantee: The text of the search is kept as typed

## main

1. [`Analyst`] types a text in the search of the tree, by Names
2. System shows in the [`Tree`] only the [`Item`]s whose ID or name holds it, and the deliverables, projects, rule sets, rules, and design systems whose name or ID holds it, in place, with the sections and the groups that lead to them open, a section with nothing found not shown, a [`Group`] that matches whole, and how many rows match ([R-5])
   - outcomes: [`Tree`].search

- ending: success

## 1a. The analyst searches by Contents

1. System shows in the [`Tree`] the [`Item`]s and the rules whose text holds it, case aside, their descriptions, fields, steps, and rules, each with its lines that match under it, and how many matches in how many items, e.g. `8 in 4 items`
   - outcomes: [`Tree`].search

- ending: success

Both combine with Starred only, and with the [`Workset`] shown: the tree shows then the items that are [`Starred`], or in the workset, that match.

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tree`]: ../model/Tree.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[R-5]: ../../../normative/R-5.md
[`Workset`]: ../../worksets/model/Workset.md
[`Starred`]: ../../worksets/model/Starred.md
