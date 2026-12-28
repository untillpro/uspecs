# UC-5: Search the hub

The analyst finds what the hub holds by its names or by its text, in place in the tree: the items of every product, and the deliverables, the repositories, the projects, the rule sets, the rules, and the design systems and their components, and the folders and the files of the Scope of each project.

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, The search
  - [Maxim]
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a specification
- success_guarantee: The [`Tree`] shows what matches in every section of the hub, in place
- minimal_guarantee: The text of the search is kept as typed

## main

1. [`Analyst`] types a text in the search of the tree, by Names
2. System shows in the [`Tree`] only the [`Item`]s whose ID or name holds it, or the ID of one of their [`OpenQuestion`]s or decisions, e.g. `Q-12`, and the deliverables, projects, rule sets, rules, and design systems whose name or ID holds it, and each [`Repository`] whose name holds it, with a row for each of its projects, or that has a project shown, with those shown alone, opening by itself while it is searched, and the components of a design system of the Library whose name holds it, each under its design system, which opens by itself while it is searched, and goes back to its own state when the search is cleared, as the parts of a project do, and the components and the subsystems of each [`Project`] whose name or what it does holds it, each under the subsystems over it and Architecture, which open by themselves while it is searched, to what matches, and go back to their own state when the search is cleared, and the folders and the files of the Scope of each [`Project`] whose name holds it, each once, under the part that holds it, inside its path, as the tree has it unsearched, the part and the subsystems over it opening by themselves to it, and under Architecture, before its parts, only those that no part holds, each under the folders over it, open, in place, with the sections and the groups that lead to them open, a section with nothing found not shown, a [`Group`] whose name holds it by its row, with only what matches under it, and how many rows match, then how many files, e.g. `3 · 2 files` ([R-5], [UC-5-R1])
   - outcomes: [`Tree`].search

- ending: success

## 1a. The analyst searches by Contents

1. System shows in the [`Tree`] the [`Item`]s, the deliverables, the projects, the rule sets, the rules, the components of a design system of the Library, and the design systems whose text holds it, case aside, their descriptions, fields, steps, and rules, and the files of the Scope of each [`Project`] whose text holds it, each with its lines that match under it, a line of a file with its number, and how many matches in how many items, then, in a specifications hub, how many lines in how many files, e.g. `8 in 4 items · 6 in 3 files` ([UC-5-R1])
   - outcomes: [`Tree`].search

- ending: success

## 1b. The analyst picks a line of a file found by Contents

1. System shows the page of the file in the preview [`Tab`], scrolled to the line, with the match on it selected ([UC-5-R1])
   - outcomes: [`Tab`]

- ending: success

Both combine with Starred only, or with the [`Workset`] shown, whichever of the two is on: the tree shows then the items that are [`Starred`], or in the workset, that match.

## Requirements

### UC-5-R1: The files searched

The search takes the folders and the files that the Scope of each project takes, as the tree shows them, and nothing that Git ignores; a project whose root is not there, as a repository not yet mounted, has none. A line found opens the page of its file, read-only as [UC-4] shows it, scrolled to the line, its match selected. Names matches the name of a folder or a file, its last part; Contents matches the text of a file, case aside, as written, a file not text left out. Names matches as the analyst types, against the list of the folders and the files kept. The box keeps every key typed: the window never writes back into it what it typed before, and sets its text only when it clears it, by Escape or its clear, or switches Names and Contents. Contents does not stop the window: it searches the items and the files apart from it, after a pause in the typing, about 300 ms, so that it begins when the analyst stops, each key typed stops the search running and begins another, and the tree shows what the last search found until the new one has found all, items and files, at once. A bar moves along the bottom edge of the box while a search by Contents runs, and while the files of the projects are listed, as after the hub is read. It finds 1000 folders and files at most by Names, and 5000 lines at most by Contents, 100 a file; a count that stopped at its limit ends in `+`. The tree shows 256 lines found at most, of the items and of the files, in its order, and counts the rest in a row at its end, e.g. `5979 more lines found, not shown: a longer text finds fewer`. The folders and the files of the projects are listed when the hub is read, and again when one comes or goes; a search by Contents runs again when the text of a file of a project changes.

- upstreams:
  - [Maxim]
- status: approved

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tree`]: ../model/Tree.md
[`Item`]: ../../hub/model/Item.md
[`OpenQuestion`]: ../../hub/model/OpenQuestion.md
[`Repository`]: ../../hub/model/Repository.md
[`Project`]: ../../hub/model/Project.md
[`Group`]: ../../hub/model/Group.md
[R-5]: ../../../normative/R-5.md
[UC-5-R1]: #uc-5-r1-the-files-searched
[`Tab`]: ../model/Tab.md
[`Workset`]: ../../worksets/model/Workset.md
[`Starred`]: ../../worksets/model/Starred.md
[UC-4]: UC-4.md
