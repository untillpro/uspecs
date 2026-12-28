# SpecTree: Tree

The tree of the side bar, the hub whole: the line of the hub, its name, and at the right end Collapse all, an icon, as VS Code has Collapse Folders on the line of the root of its tree, its name its tooltip, always shown, faint, and in the accent under the pointer, which closes every row but the sections and the kinds of the Library, and leaves every filter as it is; then its sections, each a head in capitals that folds, with its count; a row, or the head of a section, with an open row under it has Collapse too, before its star, the same icon, shown while the pointer is over it, which closes it and every row under it, a section and a kind of the Library staying as they are: Products, a row per product, its tile, its title, its counts `?n` of its open questions and `!n` of its format errors, which open the panel filtered to it, and its count, opening to its collections and its glossary; Library, its kinds, each with its rule sets or its design systems, the `default` of a kind in italics, empty, while its folder does not exist, a rule set opening to its topics, muted, and a topic to its rules, then Origins, when it has any; Deliverables; and Projects, a row per repository, its icon, a book, muted, its name, and the count of its projects, one with no project greyed, with no arrow and no count, each opening to its projects, one level deeper, each opening to Architecture, which opens as a subsystem does, to the files at the root of its Scope, then its parts, its components and its subsystems together, by name, each with its tile, CMP or SUB, a component opening to its folders and files, and a subsystem to its own, then its parts, with no row of Scope, of Components, or of Subsystems, then Rules, its own topics, as what it takes from the Library is a link of its page, never a row; and its folders and items, each row its kind tile, its ID in mono, its name, muted, a Feature its name alone, and its count, or, of a goal, a use case, or a Scenario, the sign of how far it is implemented, the sign of a contradiction with a source, when it states one, and the dot of its status, in the colour that a status badge gives it, a deferred item grey; of the items of a model, an entity with its own parts under it, an arrow before its tile, open at first, which folds them, and the rest of that model with the place of the arrow kept, so that their tiles line up; the row of the page open selected; a text that a search found marked, and the lines of an item that a search of the contents found, under it.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- when: the person browses the hub to find a page, or must see where the page open belongs
- tag: `win-spec-tree`
- uses: [`Window/ContradictsSign`], [`Window/KindTile`], [`Window/ProgressSign`]

[USPECSUI]: ../../../../../origins/USPECSUI.md
[`Window/ContradictsSign`]: ContradictsSign.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
