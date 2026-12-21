# UC-4: Open an item

The analyst opens the page of an item, of a group, or of a product, or of the Library, a design system of it, a component of one, a rule set, a rule, a deliverable, a project, a part of a project, a component of it, or a file of it, in a tab of the editor; a folder of a project has no page, as the tree shows it.

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, The page of an item, The page of a product, and Tabs
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a specification
- success_guarantee: The page shows in the active [`Tab`], and the [`Tree`] is open down to it, or will be once no filter hides its row
- minimal_guarantee: Each page is in one [`Tab`] at most

## main

1. [`Analyst`] picks an [`Item`], a [`Group`], or a [`Product`], or the [`Library`], a [`DesignSystem`] of it, a component of one, a [`RuleSet`], a rule of it, a [`Deliverable`], a [`Project`], or its Architecture, its Scope, or its Rules, a [`Component`] of it, or a file of it: a row of the tree, a link of a page, a card of the section Components of a design system, a box of an ER diagram, a crumb of the breadcrumbs, a line that the search found, or an [`OpenQuestion`] or a [`FormatError`] in the panel
2. System shows its page in the [`Tab`] that has it, or in the preview tab, which the next pick reuses, at its top, or at the mark or the match picked, makes a preview tab whose page is picked again a regular tab, and opens the [`Tree`] down to it ([Tab-BR-1], [UC-4-R1], [UC-4-R2], [UC-4-R3], [UC-4-R4], [UC-4-R6], [UC-4-R7], [UC-4-R8], [UC-4-R9], [UC-4-R10], [UC-4-R13], [UC-4-R11], [UC-4-R14], [UC-4-R15], [UC-4-R16], [UC-4-R17], [UC-4-R18], [UC-4-R19], [UC-4-R20], [UC-4-R21], [UC-4-R22], [UC-4-R23], [UC-4-R24], [UC-4-R25], [UC-4-R26])
   - outcomes: [`Tab`], [`Tree`].open

- ending: success

## 1a. The analyst picks it with Ctrl

1. System opens its page in a new regular [`Tab`], after the active one, or after the pinned tabs when the active one is among them, unless a tab has it ([Tab-BR-1])
   - outcomes: new [`Tab`] `Regular`

- ending: success

## 1b. The analyst names it with --open on the command line

1. System opens its page in the [`Tab`] that has it, or in the preview tab, or in a new one when there is none, at its top; the regular and the pinned tabs that the last run left stay ([Tab-BR-1])
   - outcomes: [`Tab`]

- ending: success

## 1c. The analyst picks a link to the Library on the page of a product or a project

1. System selects the [`RuleSet`], the [`DesignSystem`] or a component of one, or the Stakeholder that the link names in the Library, opens the [`Tree`] down to it, and shows its page in the preview [`Tab`] ([Library-BR-2], [Project-BR-1], [UC-4-R9], [UC-4-R19], [UC-4-R23])
   - outcomes: [`Tab`], [`Tree`].open

- ending: success

## 1d. The analyst picks a part of the Architecture of a project

1. System shows the page of the [`Component`] in the preview [`Tab`], with what it does and its paths, and opens its row in the [`Tree`] to its folders and files ([UC-4-R11], [UC-4-R12])
   - outcomes: [`Tab`], [`Tree`].open

- ending: success

## 1f. The analyst picks a file of a project, under a component or at the root of its Scope

1. System shows the page of the file, its text read-only with its line numbers, in the preview [`Tab`], the file read when its page opens ([UC-4-R12])
   - outcomes: [`Tab`]

- ending: success

## 1e. The analyst picks the placeholder of an empty default of the Library

1. System shows the page of the placeholder in the preview [`Tab`], with the kind of rule set, the folder it would be, that it holds for every product or every project of its kind, and that its first rule makes it ([Library-BR-1], [UC-4-R9])
   - outcomes: [`Tab`]

- ending: success

## 1g. The analyst names with --open an ID that the specification does not have

1. System shows the window as the last run left it, and names the ID in a notification

- ending: fail

## 2a. A filter of the tree, its search, Starred only, or the workset shown, hides the row of the page

1. System shows the page, and leaves the filter, and what the tree shows, as they are
2. [`Analyst`] turns the filter off
3. System opens the [`Tree`] down to the row of the page then open
   - outcomes: [`Tree`].open

- ending: success

## Requirements

### UC-4-R1: The page of an item

The page of an item shows its kind, its ID, its name, its status, its fields, and its body, with every link clickable; then its sections, each under a rule, its heading in capitals and its count, and folded by a click on its head: what its kind holds, such as the paths and the requirements of a use case, or the fields and the rules of an element, then its links, what links it, and its format errors; and, on a page of two sections or more, a bar of them over them, which stays over the page as it scrolls, with the icon Collapse all at its end. Its status, the verdict of a review, and how a path ends are each a word in a colour: approved, pass, and success green, proposed blue, deferred grey, as the item waits and is no warning, and rejected and fail red.

- upstreams:
  - [USPECSUI]
    - part: README.md, The page of an item
- status: approved

The body of an item, what its file writes after its fields, up to its next item or `##`, shows right after its fields, under no heading of its own: its paragraphs, its lists, of bullets or numbered, its tables, its fenced code, as written, but a block of Mermaid drawn as its diagram ([UC-4-R14]), and its quotes, which the parser reads as it reads the rest of the file, with no Markdown renderer; its link definitions are not shown, as its links open their items, as everywhere on the page; its words in backticks are code; and each [`OpenQuestion`] in it is a box of its own, or, a mark of before 0.35, marked in its text ([UC-4-R21]), an open question of the item, as `uspecs.py` counts those in the lines of the item, but a decision. The body of a lookup is its rows, the section Rows, after the section Fields.

The sections of a page are those of these that it has, in this order: Fields, the fields of a model element; Rows, the rows of a lookup; Drawing, the drawing of an interaction context or of a component, its switches over it, and Parts, the parts of an interaction context; States, the states of an Entity, the values of the Enum of each of its lifecycles, each with the use cases whose steps set it, or the rule that computes the lifecycle, and those whose precondition needs it; Steps, the steps of a Scenario; Requirements, the requirements of a use case, Rules, the rules of an element, Entity grants, the entity grants of an access rule, or Channel grants, the channel grants of a channel; Use cases, the use cases of a goal, or Scenarios, those of a use case ([UC-4-R15]); Contradictions, what the item departs from in its sources ([UC-4-R20]); then Upstream, Downstream, Names, and Named by ([UC-4-R2]), and Format errors; a use case has its conditions and its paths first ([UC-4-R8]). The bar of a page of two sections or more comes after its body, a pill per section with its count, the section in view marked, and a click going to its section, unfolded, under the bar; and at its right end one toggle, an icon, its name its tooltip: Collapse all sections, which folds every section to its head, so that the page is a list of their heads, and Expand all sections, while every section is folded, which unfolds them all, what is folded inside a section as it was. A page of one section has no bar, as a bar of one goes nowhere. What is folded on a page stays folded while the window is open, and a pick of an open question or a problem in the panel, or of a line that the search found, unfolds the page it opens, so that what it opens at shows.

The fields of a model element are a table of Field, Type, and Note: the identity of an Entity first, after a key, or `a generated ID; none stated` when its file states none; then each field, with how many values it holds after its type, and the inner fields of an inline ValueObject under it. The states of an Entity show each with the use cases that set it and those that need it. The requirements of a use case, the rules of an element, and the grants of an access rule are each a card in their section, on the page of what holds them: its ID, its name, its status, and, for a requirement of a use case, the steps and the paths of the use case that cite it, where it applies; its statement; its fields, its upstreams with their parts, where it holds, `applies_in`, and the actors, the scope, what it leaves out, and the operations of a grant; and its body, as the body of an item, from the file of what holds it.

### UC-4-R2: What it links, and what links it

The page of an item lists what it and its parts link, and what links them, in four sections, each shown only when it has a row, so that what an item rests on is apart from what it only names: Upstream, the items that they name as their upstreams; Downstream, the items that name them as an upstream; Names, the other items that they link; and Named by, the other items that link them; an item linked both ways is in Upstream, or in Downstream, alone. Each is a table of context, ID, and name, sorted by context, the items of the product first, then by ID; Downstream and Named by name the steps that link, too. A goal, a use case, a Scenario, or an item that writes it among them has, after its ID, the sign of how far it is implemented, and the use cases of a goal and the Scenarios of a use case have a section of their own in place of their rows ([UC-4-R15]).

- upstreams:
  - [USPECSUI]
    - part: README.md, The page of an item
- status: approved

### UC-4-R3: The Product page

The Product page shows the fields of the product, the rule sets of the Library it takes among them, those with rules, each a link ([Library-BR-2]), its star, and the version of the format it is written in, `SpecsHub 0.14`, marked when it is newer than uspecsui reads; then its sections, under a bar of them, as the page of an item has it ([UC-4-R1]): Goals, its goals and how far each is implemented ([UC-4-R15]), and every problem; not its other items, which the tree shows, nor its open questions, which the panel lists, each in the box where it stands ([UC-4-R21]).

- upstreams:
  - [USPECSUI]
    - part: README.md, The page of a product
- status: approved

### UC-4-R4: The page of a group

The page of a collection, a topic, or a Context shows its title, the text of its index before its first `##`, and its topics, each with the first sentence of what it holds and its number of items; not its items, which the tree shows under it, but the page of a design system shows its components as cards, under the groups of its index, which are not listed as its topics, as the section Components heads them ([UC-4-R22], [UC-4-R26]). The page of a model shows what links its entities too, its ER diagram ([UC-4-R16]).

- upstreams:
  - [USPECSUI]
    - part: src/app.rs, collection_page
- status: approved

### UC-4-R5: A menu of the siblings of a crumb

Each crumb of the breadcrumbs opens a menu of its siblings, as the breadcrumbs of VS Code have it.

- upstreams:
  - [Maxim]
- status: deferred

Each crumb opens its page now, as a link does; the menus come later.

### UC-4-R6: The design of a product

The page of an interaction context of the design shows its drawing, or each of its named drawings, drawn in a frame of its own by the design system that its channel names, then the extension of it of the channel, with the profile of the channel, in each theme and layout that the design system names, opening in the layout that its channel design names, or else in the first, in a layout that gives the size of its screen laid out at that size inside the plain outline of a device, a rounded dark bezel, one look for any layout, and otherwise at the size its content needs, and fitted to the width of the page, the outline whole, or zoomed ([R-UX-3]), and drawn again as their files change; then its parts, each component with what it does there, the steps it serves, and the fields it shows. The page of a component draws it alone, with no outline, as each drawing that places it writes it, but a placement as a thumbnail of the section Components ([UC-4-R25]), a place each in a switch, or, when no drawing places it, inside the components that use it, in their places; the frame of a channel, which each drawing of the channel is whole, is drawn once, empty, with the attributes that the first drawing that places it gives it, and, in a layout that gives the size of its screen, at that size inside the outline of a device, as the drawings of the interaction contexts are. A step of a use case names the interaction contexts that support it, a component its tag, and a channel with a design the folder of its design; a channel names the deliverables that provide it, Delivered by, each linked.

- upstreams:
  - [Maxim]
- status: approved

The drawing is drawn as the anatomy that the checker writes draws it, and scaled down to the width of the page when it is wider; rather than that anatomy itself, which is stale until the checker writes it again. The anatomy opens in a window of its own, where the parts of the drawing are named under the mouse, from a button; and the navigation map of a channel opens the same way, from the pages of each of its interaction contexts, and of the folder of its design. A component alone has the width, the face, the colours, and the ground that it has where its drawing places it. Whether a page that the checker writes is up to date is for `uspecs.py` to say: it compares the page with what it writes, while the time of a file does not tell, as the checker writes a page only when it changes.

### UC-4-R7: Inline links that open what they name

An inline link, its text in brackets and its target in parentheses after them, as Markdown writes one, in the description, the fields, or the body of an item, or in the text of a group, opens what its target names, its path resolved from the file that holds it, as `uspecs.py` resolves the links of a file: a term or a section of the glossary, the glossary at it; an item, a Feature, a folder, or the product, its page; and a page outside, the browser of the system.

- upstreams:
  - [Maxim]
- status: approved

A link to a term of the glossary, to `glossary.md#qr-code` from the root, is drawn as a term, dotted under it, and opens the glossary at the term, its row marked, its section open, and the search cleared, as an open question of a term does; a link to a section of it, to `glossary.md#payment`, opens it at the heading of the section, open; and a link to the glossary itself, at its top. A link to a page outside, `https://` or `http://`, and the url of an origin, open in the browser of the system, drawn in the accent with an icon after them, their URL as their tooltip; a URL of another scheme, such as `mailto:`, is not opened. A link to a `.feature` file opens the page of its Feature; to a folder, or to its `_index.md`, the page of its group; to the file of an item, the page of the item, or of the one at the heading that its anchor names, such as a requirement of a use case; and to the `_index.md` of the product, the Product page; each in the accent, with what it opens as its tooltip, and, with Ctrl, in a new regular [`Tab`], as a link of a page opens one. A link to a file that the model does not read, such as a stylesheet of the design or a page that the checker writes, or to no file at all, is drawn as written, dotted under it, its path as its tooltip, and opens nothing. An inline link is no link of the item, as `uspecs.py` counts none: what it names is not among what the item links, and the item is not among what links it.

### UC-4-R8: The page of a use case

The page of a use case has its paths first among its sections, before those of every page of an item ([UC-4-R1]): Conditions, its precondition and its guarantees, a section of their own and not fields of its head; then Paths, the section that a use case is about, its pill in bold in the bar, under a thick rule, its heading larger, both in the colour of the text, as colour on the page means a status, an ending, or how far something is implemented only: its main path, a card with its label on a dark pill, and under each of its steps a chip of each extension that starts at it, its label and how it ends, coloured by it, a click going to its card, and the chips of the extensions of any step in its head; then the extensions, a card each, its rail coloured by how it ends, its head its label, its condition, the step where it starts, and its ending, and folded by a click on its head, the icon Collapse extensions, at the right end of the head of Paths, folding them all, and Expand extensions, when all are folded, unfolding them. Then its requirements, a card each, where it applies, and its Scenarios ([UC-4-R15]).

- upstreams: [Maxim]
- status: approved

How a path ends is a word and a colour, as a status is: success green, fail red, and back grey, with the step it goes back to. A step of a path shows its number, its text, the interaction contexts that support it, and its outcomes, and its open questions are marked, as in the body of an item; the open questions and the decisions of a path, which stand after its steps, are boxes after them ([UC-4-R21]). A link to a step, as the card of a requirement shows the steps that cite it, goes to the step on the page of the use case, its path and Paths unfolded, under the bar, and marks it for a moment; with Ctrl, it opens the page of the step in a new regular [`Tab`]. A folded extension stays folded while the window is open, as a section does, and Collapse all sections and Expand all sections leave it as it is. The page of a path draws the path as its use case does, a card after its fields, a chip of an extension opening its page.

### UC-4-R9: The pages of the Library, a rule set, and a rule

The page of the Library shows its folder, then a table of its design systems, with the profiles of each and the shells that name it, and a table of its rule sets, with the kind, the count of rules, and what each applies to, `all products` or `all projects` for a `default`. The page of a design system of the Library shows its description, its fields, the sections of its index but Rules, Taken by, the products whose design names it in `- ds:`, and Components ([UC-4-R22]), each of its components with a page of its own ([UC-4-R23]). The page of a rule set shows its kind, its folder, what it applies to, and its rules by topic, a card each; that of a placeholder, what it would hold, and that its first rule makes it, with no rules. The page of a rule shows its rule set as its chip, the Library or the project it is of, its ID, its statement, and its status, its When and what it applies to as its fields, and its Violation and its Fix as its body.

- upstreams:
  - [Maxim]
- status: approved

The breadcrumbs of a rule start at the hub, then its place, then the kind, the rule set, and the topic, e.g. `uspecs › Library › Code rule sets › python › Scripts › CR-2`.

### UC-4-R10: The page of a project

The page of a project shows its root, its stack, its owner and the owners of its parts ([UC-4-R19]), the rule sets it names, the deliverables built from it, Deliverables, and those it builds and releases, Builds, each linked, as its fields, then its sections, its Architecture first, Parts, its components and its subsystems together, by name, a line each, folded until it is opened, as the Architecture shows them, and its flows, then Scope, its root and its patterns, as a `.gitignore` reads them, then the rest of its file, and Rules last, the links to the rule sets of the Library that hold for it and have rules, each with its count of rules, then its own rules; its sections of what it requires, its commands, its checks, what it exposes, and what it uses being the rest, as its file has them; its file keeps `## Scope` first, as the format has it.

- upstreams:
  - [Maxim]
- status: approved

### UC-4-R11: The page of the Architecture of a project

The page of the Architecture of a project, or of a subsystem of it, shows its parts in one section, Parts, folded until it is opened, its head or its link in the bar opening it, its components and its subsystems together, by name, case aside, each once, a line each, its tile, CMP or SUB, its name, a link to its page, each of its paths a link of its own, a file to its page and a folder to its row in the tree, and what it does, its code drawn; its subsystems, each linking its page; its flows, the diagram of its `## Flows` drawn, then the diagram of each foundation part under its name, its `### `, its nodes its components, its subsystems, and its neighbours, a neighbour drawn dashed; and what the project uses. The page of a subsystem with a file of its own is the Architecture of it, drawn from its file: that it is a subsystem of its project, a link, its description, its path, its owner ([UC-4-R19]), its parts, its flows, and the rest of its sections; so a diagram shows on the page of the project or of the subsystem whose flows it draws alone. A click on a node of these diagrams, on the page of the project too, that names a component, a subsystem, or a project of the hub that the project uses opens its page, with Ctrl, Cmd on macOS, in a regular tab, in place and expanded alike, which closes the expanded one; one on any other node, an actor, a technology node, an external system, or a node of several names, opens nothing. The row of Architecture in the tree opens its page, and opens as a subsystem does, to the files at the root of the project, then its parts, its count that of its parts; the tree has no row of Components or Subsystems.

- upstreams:
  - [Maxim]
- status: approved

Each component is a link to its page ([UC-4-R12]), as a pick of it in the tree, or of its node in the diagram, opens it.

### UC-4-R12: The pages of a component and a file

The page of a component, or of a subsystem of a hub before 0.26 written as a line of its parent alone, shows its name, what it does, its project, its subsystem, its owner ([UC-4-R19]), and its paths, each a link: a file to its page, and a folder, which has no page, to its row in the tree, under the component, opened with the rows over it; the tree shows the folders and files, so no page lists them. A file at the root of the Scope is a row under Architecture, before its parts, and a folder is reached through the component whose path names it, or, when no component holds it, through its own row under Architecture, after those files ([R-5]); the tree has no row of Scope, and a file opened, picked by a link or a search, opens the rows over it, the project, Architecture, each subsystem over the component that holds it, the component, and its folders. A folder is a row of the tree alone: a click opens or closes it, and a folder in the breadcrumbs of a file is plain text. The breadcrumbs of a folder or a file follow its components, not its Scope: the project, Architecture, each subsystem over the component that holds it, and the component, each a link to its page, then the path of the component, whole, the component being, of those whose paths hold the file, the one whose path is the longest, and each folder below it down to it, `uspecs › Projects › uspecsui › Architecture › App › Window › src/app/window/ › tabs.rs`; a file at the root, the project, Architecture, then the file, and a path that no component holds, the project, Architecture, then its folders. The breadcrumbs of the page of a component are the project, Architecture, and each subsystem over it, each a link, then the component. The page of Scope, a link of the page of the project, shows its root and the section `## Scope` of the file, with its patterns. The page of a file shows its path, the component it is of, its size, and its text, read-only, in a monospaced face, with its line numbers, colored by its language, as an editor colors it, its keywords, strings, comments, functions, types, and numbers each in a color of the look and the appearance, when its name tells its language, or, when its name tells none, its first line, `#!`, by the program it runs, as `#!/bin/sh` Bash or `#!/usr/bin/env python3` Python, and the file is of 256 KB at most, plain otherwise; a file over 1 MB shows a warning that it is too large, and its first megabyte alone, and a file that is not text says so, and shows nothing of it.

- upstreams:
  - [Maxim]
- status: approved

A folder is read when it is first opened in the tree, one level, its listing kept and read again when the folder changes; a file is read when its page opens; neither is read on the thread of the window, so that a large folder or a slow disk never stops it. The right-click menu of a folder in the tree, or of a file in the tree and on its page, opens it on the remote, Open Folder on Remote or Open File on Remote, or in the editor of the system, Open in Editor.

### UC-4-R13: The page of a deliverable

The page of a deliverable shows its kind, how it is delivered, the projects it is built from, Built from, the project that builds and releases it, Built by, e.g. its DevOps project, each linked, and its builds, as its fields; then the channels it provides, Channels, by product, each linked to the channel.

- upstreams:
  - [Maxim]
- status: approved

### UC-4-R14: A diagram of Mermaid

A fenced block of Mermaid, ```` ```mermaid ````, on any page, in the body of an item or in the text of a page of the specifications hub, such as the `## Flows` of a project or a subsystem, or the flows of a deliverable, is drawn as its diagram, as GitHub draws it, in the theme of Mermaid of the appearance, `default` when it is light and `dark` when it is dark, its edges curved, in the face of the page, and drawn again when its text or the appearance changes; no wider than the page, scaled down to it, and centred; with its `classDef` styles. A block that Mermaid cannot read shows its text as code, as written, and under it, muted, `The diagram could not be drawn:` and why. A diagram drawn is zoomed and moved in its place ([R-UX-3]), and has its tools at its top right on a hover, [`Window/Diagram`]: Zoom out, Zoom in, and Fit; Expand opens it over the window, fit to it, where it is zoomed too, and Escape, its close, or a click outside closes it; Copy copies its text.

- upstreams:
  - [Maxim]
- status: approved

Mermaid ships inside the app, a release pinned, and is loaded when a page first shows a diagram, nothing fetched; it draws as its strict level of security has it, so that no script and no click written in the block runs; what a click on a node opens, uspecsui alone decides, in the flows of a project or a subsystem ([UC-4-R11]) and in the ER diagram of a model ([UC-4-R17]), and in any other diagram a node opens nothing. Find in the page finds the text of a block that cannot be drawn, and not the text of a diagram.

### UC-4-R15: How far it is implemented

The window shows how far each goal, use case, and Scenario is implemented, worked out from the flags of the Scenarios, and each item that writes it itself, such as a requirement that no Scenario verifies ([Item-BR-2]), so that the analyst sees what is built at once, on the Product page, with no read of the code: by one sign, green, the same everywhere, a filled check, verified, a check in a ring, implemented, a half-filled ring, partly implemented, and an empty ring, grey, not implemented, its word its tooltip, and none for what has no Scenarios and writes none, as nobody has said how far it is. The sign is on the row of the item in the tree, before the dot of its status; on the head of its page, after its status, with its count, e.g. `2 of 3 Scenarios implemented`, or its word, for an item that writes it, which its fields then leave out; on the head of each path of a use case, its tooltip the Scenarios that check it; on a Scenario on the page of its Feature; and after its ID in a table of links.

- upstreams:
  - [Maxim]
- status: approved

Three sections list it, a row each, which a click opens to the rows under it, or folds, folded until it is opened, then kept as it is left while the window is open, its chip opening its page and the row staying as it is:

- Goals, the section that the Product page is about: what the use cases of the product come to, each counted once, e.g. `3 of 12 use cases implemented`, and how many have each sign, which says what the sign means; then each goal, by its ID, its sign, its name, a bar of a segment per use case, full when it is implemented and half when partly, and how many of its use cases are, opening to its use cases, and a use case to its Scenarios; then Use cases of no goal, a last row, when a use case, such as one of a requirement alone, is directly downstream of none
- Use cases, the section that the page of a goal is about: the same of the goal alone, its use cases first, then those not counted, a Journey, a deferred, or a rejected one, each saying so
- Scenarios, on the page of a use case: each Scenario, by the order of the page, with the paths and the requirements that it checks, e.g. `2a` or `R1`, its name, and its word; and each path with none, its condition, and `no Scenario`, or `no Scenario of the whole path` when only its steps have one

A row of a use case shows its count, e.g. `2 of 3 Scenarios`, and, before it, what the count leaves out: its status when it is not approved, how many of its Scenarios are verified, and how many of its paths have no Scenario, for which it is not implemented though every Scenario of it is. Find in the page finds the text of a folded row, and unfolds the rows over it. The window flags no Scenario, as its file does: the engineers set `@implemented`, as the last step of the plan of a change, and quality assurance `@verified`.

### UC-4-R16: The page of a model

The page of a model that has an entity, that of a Context or of the product, shows a preview of its ER diagram ([UC-4-R17]), in a section of its own, ER diagram, after its text and before its topics: the diagram whole, fit to the width of the page and at most 420 pixels high, and over it its filter, how many entities and links it shows, its zoom ([R-UX-3]), and the button Open in a window. A click on a box opens the page of its entity, and one beside the boxes nothing; the button alone opens the diagram in its window, with the filter of the preview.

- upstreams: [Maxim]
- status: approved

The preview keeps its height while its filter narrows it, so that the page stays still as one types, and its filter while uspecsui is open, so that Back from the page of an entity shows it as it was left. The tree shows which entities form one whole ([R-5]), so the page has no list of them.

### UC-4-R17: The ER diagram of a model

The ER diagram of a model shows how its entities link each other, and those of other models: a box per entity, its name its ID, one of another model in grey, with its Context before it, `menu/Article`; and a line per two entities that a field links, from the one that has the field, named by the field, with how many it links at its end. A field links an entity when its type names it. A filter narrows the diagram, and it opens in a window of its own, one per model, where a click on a box opens the page of its entity in the main window, while the diagram stays as it is.

- upstreams: [Maxim]
- status: approved

What the diagram shows:

- The fields that link the same two entities share one line, named by all of them, `created_by, closed_by`
- No line between an owner and what it owns, in either direction, as the tree shows those ([R-5]); one between two parts of the same whole stays, as neither owns the other
- The links that its own entities make, and none that the entities of another model make to them
- A value object has no box: what it links is linked by the entity that holds it, its line named by the path of the field, `lines.article`, and many when the value object is held many times
- An enum, a lookup, and any other element have no box

Its filter, the same in the preview and in the window:

- Shows the entities whose name, with the Context of one of another model, holds the text, case aside, each with a thick border, and those that they link or that link them, with the lines between a match and these alone; the text in quotes, `"Order"`, matches the entity of that name alone, where `Order` matches `OrderLine` too
- Says how many it shows of how many, `3 of 9 entities · 2 of 7 links`, or that no entity matches; Escape or its × clears it

Its window stands beside the main one, as the window of an anatomy does ([UC-4-R6]), named by its model, `sales · ER diagram · uspecsui`; opened again, it comes to the front, with the filter of the preview, and from then on each has its own. The diagram is zoomed and moved there ([R-UX-3]), and Fit shows it whole, as it is when it opens, when its filter changes, and as the window is sized, until one zooms or moves it. It is drawn again when the specification or the appearance changes, and closes with the main window.

Both draw it with the Mermaid that ships inside the app ([UC-4-R14]), in the colours of the look, the boxes of the model in the accent; a click on a box with Ctrl opens its page in a new regular [`Tab`].

### UC-4-R18: What a Scenario verifies

The page of a Feature, under the name of each of its Scenarios, and the page of a Scenario, under its head, show what the Scenario verifies, in one line, Verifies: each path, requirement, and other item that its tags name, a link to its page, in the order of the file.

- upstreams: [Maxim]
- status: approved

Each is shown by its kind and its whole ID, e.g. `UC-1-main`, with its name as its tooltip, or, for a main path, which has no name, `The main path of UC-1 Place an order`. The ID of the Scenario, its status, its flag, and `@nfr` are not in the line, as the head shows them. A tag that names no item, such as a mistyped one, is shown as written, dotted under it, and opens nothing, as an inline link that names nothing does ([UC-4-R7]). A Scenario with no such tag has no line. The page of a Scenario keeps its table of what it links too, as every page of an item has it ([UC-4-R2]).

### UC-4-R19: Who owns a project and its parts

The page of a project shows its owner, Owner, a link to the Stakeholder of the Library that its file names, and, when it has owners of parts, Part owners, a line each: a link to the Stakeholder, what they answer for, and their components and subsystems, each a link to its page. The page of a component or a subsystem shows its one owner, Owner, a link: the owner of parts who has it among their parts, else the owner of the subsystem it is in, else the owner of the project. The page of a Stakeholder of the Library that owns a project or a part of one has the section Owns, its count that of its projects: a line per project, a link, those they own whole first, then those with parts of theirs, each with what they answer for and their parts, each a link.

- upstreams:
  - [Maxim]
- status: approved

So whoever has a question about a part sees whom to ask, with no rule to work out, and whoever owns parts sees them all at once, across the projects of the hub. An owner is a link by their ID, e.g. `JaneDoe`, with what their file says of them as its tooltip; one written in plain text, as before 0.31, or whose Stakeholder the Library does not have, is text, as written. The page of a Stakeholder opens as the page of an item, from its row under Origins of the Library too, its breadcrumbs starting at the hub, as those of a rule do, e.g. `shop › Library › Origins › JaneDoe`. A Stakeholder of a product has no such section, as a project names no product.

### UC-4-R20: What an item contradicts in its sources

The page of an item that states a contradiction with a source, in `contradicts` of an upstream, has the section Contradictions, its count that of the contradictions: a row each, the source, a link to its page, the part of it that the upstream names, what the source says, and why the item departs from it. The page of an item whose parts state some, such as the requirements of a use case, lists theirs too, each with a link to its part. An item that states one, or a part of which does, has a sign, not equal, wherever it is listed, in the tree, in the tables of links, and among the use cases of the Product page and of a goal, and after its status on the head of its page and on its card, its tooltip the sources, each with its part, e.g. `contradicts PRD R-QR-9`.

- upstreams:
  - [Maxim]
- status: approved

So whoever compares the product with its source sees at once that the difference is a decision, and not a fault. The sign is in the colour of a note, no warning. A contradiction that no item states is not shown, as uspecsui reads no source. The upstreams of the item, among its fields, show it too, as its file writes it.

### UC-4-R21: An open question, and a decision, as a box of its own

An [`OpenQuestion`] in the body of an item, after the steps of a path, or in the entry of a term of the glossary, shows as a box of its own, as GitHub draws its alert, its rail and its head in the colour of its severity: high red, as a caution, medium and low amber, as a warning; its head its ID, in mono, its severity, its kind, and who answers it, a link; then its question, its quotes, each set off as a quote, with where it is, its problem, the readings of an ambiguity a list under it, `…` last when more are possible, and its proposed answer, after Proposed. A decision is a quieter box, in a neutral colour, as GitHub draws a note: its ID, Decided, who decided it, a link, and when; its question, and the decision.

- upstreams: [Maxim]
- status: approved

The box of the open question picked in the panel is marked, and the page scrolls to it. The mark of an open question of a specification of before 0.35, which has no ID, stays marked in the text that it ends, with who answers it and the kind of its semantic problem, in the colour of a warning. An alert that is no open question, one with no ID in bold on its second line, or one in a list, which GitHub draws as a quote, is a quote of the body. A page has no section of its open questions, as each is read in its box, where it stands, and found in the panel ([UC-11]).

### UC-4-R22: The components of a design system

The page of a design system, of the Library, of a product, `design/ds/<name>`, or the extension of it of a channel, `design/channels/<channel>/ds`, has the section Components, its count that of its components, and a card per component, by name, case aside: a thumbnail of the component, its name, its tag in mono, the clause of its description, its text up to the first `.`, `;`, or `:` outside backticks, when to choose it, its `when`, when it has one, and how it is used, `used by 4`, the interaction contexts that place it directly, each once whatever its drawings, or `inside other components`, when none places it directly and it is drawn inside a component that one places, at any depth, and no such line otherwise; a design system with no components shows `None` in the section.

- upstreams: [Maxim]
- status: approved

So the analyst sees the components of a design system together, how each looks and what it is for, and finds one without opening them one by one.

The thumbnail draws the component as the first place of the switch of its page draws it ([UC-4-R6]): as the first interaction context that places it places it, or, for a component that only other components draw, inside the first of them in the order of the switch of its page, in its place there, and the frame of a channel empty; shrunk into its box, so that its text and its shape still read. The thumbnails show together, as soon as the section shows, and are drawn again as the files of the design system or of the interaction contexts change, as a drawing is ([UC-4-R6]). A component that draws only in a window of its own, as the ER diagram of a model does, shows `Drawn in a window of its own` in its box, and its drawing on its page; one that no interaction context places, directly or through the components that draw it, shows `No interaction context uses it`. For a design system of the Library, the interaction contexts are those of the products that take it, by `- ds:` of their design, its thumbnails drawn with the files of the first of them, whose components win where two products draw one tag apart, and when no product takes it, every card shows `No interaction context uses it` ([UC-4-R23]). What is no use of a component is in [UC-4-R25], the search of the section in [UC-4-R24], and its groups in [UC-4-R26]. A click on a card is a pick of its component, a double click two picks, and a click with Ctrl a pick with Ctrl, as 1a has it.

### UC-4-R23: The page of a component of a design system of the Library

Each component of a [`DesignSystem`] of the Library has a page of its own, as a component of a product has ([UC-4-R6]): its head, with its ID, its title, its status, its description, and its tag, then its drawing, in each place that an interaction context of a product that takes the design system, by `- ds:` of its design, gives it; a component of a design system that no product takes has no drawing.

- upstreams: [Maxim]
- status: approved

Its breadcrumbs start at the hub, then the Library, Design systems, and the design system, each a link, then the component, as those of a rule do ([UC-4-R9]), e.g. `shop › Library › Design systems › brand › Button`.

### UC-4-R24: The search of the section Components

The search box of the section Components of the page of a design system narrows its cards, as one types, to the components whose name, title, tag, description, or `when` holds its text, case aside, the text marked where the card shows it, and the count of the section reads how many it shows of how many, `3 of 40`; when no component holds it, the section says `No component holds “zebra”`.

- upstreams: [Maxim]
- status: approved

### UC-4-R25: A thumbnail is no use of its component

A component placed in a drawing inside the section Components of the page of a design system, as a thumbnail of that section, is no use of it: it is not counted in `used by` ([UC-4-R22]), and no thumbnail, and no place of the page of a component ([UC-4-R6]), is drawn from such a placement; the thumbnails inside the drawing of the section are drawn empty.

- upstreams: [Maxim]
- status: approved

So the card of the component that draws the section shows the section with its boxes empty, and draws no thumbnail of itself.

### UC-4-R26: The groups of the section Components

When the index of `components/` of a design system has groups, its `##` headers, the `###` and `####` within them, or its subfolders, each by the title of its index, the section Components shows its cards under them, in the order of the index: a pill per group of the first level, with its count, in the bar of the sections of the page, in the place of Components, which shows for one group too, the group in view marked, as a section is ([UC-4-R1]), and each such group under a heading as that of a section, its twisty, its name in capitals, and its count, its cards by name, then those of each group within it under a heading of their own, and the cards in no group last, under `Ungrouped`, which has no pill; with no group, one grid by name.

- upstreams: [Maxim]
- status: approved

So the analyst finds a component of a large design system by what it is for, as its index groups it, and reaches a group at once.

A click on the heading of a group folds it, its heading alone left, with its count, or opens it, and does nothing while the search holds a text, and the groups folded stay so when the page of the design system shows again, while uspecsui runs. A click on its pill opens its group and scrolls the page to it, under the bar, and while the search holds a text only scrolls. While the search holds a text ([UC-4-R24]), a group with no match is left out and its pill dimmed, the count of a group and of its pill read how many it shows of how many, `3 of 9`, and a group folded that holds a match shows open, folded again once the text is cleared. The [`Tree`] shows the same groups, and a click on the row of one opens the page of the design system at the group of the first level that holds it, open, as its pill does ([R-5]).

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tab`]: ../model/Tab.md
[`Tree`]: ../model/Tree.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Product`]: ../../hub/model/Product.md
[`Library`]: ../../hub/model/Library.md
[`DesignSystem`]: ../../hub/model/DesignSystem.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`Deliverable`]: ../../hub/model/Deliverable.md
[`Project`]: ../../hub/model/Project.md
[`Component`]: ../../hub/model/Component.md
[`OpenQuestion`]: ../../hub/model/OpenQuestion.md
[`FormatError`]: ../../hub/model/FormatError.md
[Tab-BR-1]: ../model/Tab.md#tab-br-1-one-tab-per-page
[UC-4-R1]: #uc-4-r1-the-page-of-an-item
[UC-4-R2]: #uc-4-r2-what-it-links-and-what-links-it
[UC-4-R3]: #uc-4-r3-the-product-page
[UC-4-R4]: #uc-4-r4-the-page-of-a-group
[UC-4-R6]: #uc-4-r6-the-design-of-a-product
[UC-4-R7]: #uc-4-r7-inline-links-that-open-what-they-name
[UC-4-R8]: #uc-4-r8-the-page-of-a-use-case
[UC-4-R9]: #uc-4-r9-the-pages-of-the-library-a-rule-set-and-a-rule
[UC-4-R10]: #uc-4-r10-the-page-of-a-project
[UC-4-R13]: #uc-4-r13-the-page-of-a-deliverable
[UC-4-R11]: #uc-4-r11-the-page-of-the-architecture-of-a-project
[UC-4-R14]: #uc-4-r14-a-diagram-of-mermaid
[UC-4-R15]: #uc-4-r15-how-far-it-is-implemented
[UC-4-R16]: #uc-4-r16-the-page-of-a-model
[UC-4-R17]: #uc-4-r17-the-er-diagram-of-a-model
[UC-4-R18]: #uc-4-r18-what-a-scenario-verifies
[UC-4-R19]: #uc-4-r19-who-owns-a-project-and-its-parts
[UC-4-R20]: #uc-4-r20-what-an-item-contradicts-in-its-sources
[UC-4-R21]: #uc-4-r21-an-open-question-and-a-decision-as-a-box-of-its-own
[UC-4-R22]: #uc-4-r22-the-components-of-a-design-system
[UC-4-R23]: #uc-4-r23-the-page-of-a-component-of-a-design-system-of-the-library
[UC-4-R24]: #uc-4-r24-the-search-of-the-section-components
[UC-4-R25]: #uc-4-r25-a-thumbnail-is-no-use-of-its-component
[UC-4-R26]: #uc-4-r26-the-groups-of-the-section-components
[Library-BR-2]: ../../hub/model/Library.md#library-br-2-what-is-taken-from-the-library-is-a-link-of-the-page-that-takes-it
[Project-BR-1]: ../../hub/model/Project.md#project-br-1-a-link-names-the-rule-set-by-its-path
[UC-4-R12]: #uc-4-r12-the-pages-of-a-component-and-a-file
[Library-BR-1]: ../../hub/model/Library.md#library-br-1-its-kinds-and-their-defaults-always
[Maxim]: ../../../origins/Maxim.md
[R-UX-3]: ../../../normative/R-UX-3.md
[R-5]: ../../../normative/R-5.md
[Item-BR-2]: ../../hub/model/Item.md#item-br-2-how-far-it-is-implemented

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Tab`]: ../model/Tab.md
[`Tree`]: ../model/Tree.md
[`Item`]: ../../hub/model/Item.md
[`Group`]: ../../hub/model/Group.md
[`Product`]: ../../hub/model/Product.md
[`Library`]: ../../hub/model/Library.md
[`DesignSystem`]: ../../hub/model/DesignSystem.md
[`RuleSet`]: ../../hub/model/RuleSet.md
[`Deliverable`]: ../../hub/model/Deliverable.md
[`Project`]: ../../hub/model/Project.md
[`Component`]: ../../hub/model/Component.md
[`OpenQuestion`]: ../../hub/model/OpenQuestion.md
[`FormatError`]: ../../hub/model/FormatError.md
[Tab-BR-1]: ../model/Tab.md#tab-br-1-one-tab-per-page
[UC-4-R1]: #uc-4-r1-the-page-of-an-item
[UC-4-R2]: #uc-4-r2-what-it-links-and-what-links-it
[UC-4-R3]: #uc-4-r3-the-product-page
[UC-4-R4]: #uc-4-r4-the-page-of-a-group
[UC-4-R6]: #uc-4-r6-the-design-of-a-product
[UC-4-R7]: #uc-4-r7-inline-links-that-open-what-they-name
[UC-4-R8]: #uc-4-r8-the-page-of-a-use-case
[UC-4-R9]: #uc-4-r9-the-pages-of-the-library-a-rule-set-and-a-rule
[UC-4-R10]: #uc-4-r10-the-page-of-a-project
[UC-4-R13]: #uc-4-r13-the-page-of-a-deliverable
[UC-4-R11]: #uc-4-r11-the-page-of-the-architecture-of-a-project
[UC-4-R14]: #uc-4-r14-a-diagram-of-mermaid
[UC-4-R15]: #uc-4-r15-how-far-it-is-implemented
[UC-4-R16]: #uc-4-r16-the-page-of-a-model
[UC-4-R17]: #uc-4-r17-the-er-diagram-of-a-model
[UC-4-R18]: #uc-4-r18-what-a-scenario-verifies
[UC-4-R19]: #uc-4-r19-who-owns-a-project-and-its-parts
[UC-4-R20]: #uc-4-r20-what-an-item-contradicts-in-its-sources
[UC-4-R21]: #uc-4-r21-an-open-question-and-a-decision-as-a-box-of-its-own
[UC-4-R22]: #uc-4-r22-the-components-of-a-design-system
[UC-4-R23]: #uc-4-r23-the-page-of-a-component-of-a-design-system-of-the-library
[UC-4-R24]: #uc-4-r24-the-search-of-the-section-components
[UC-4-R25]: #uc-4-r25-a-thumbnail-is-no-use-of-its-component
[UC-4-R26]: #uc-4-r26-the-groups-of-the-section-components
[Library-BR-2]: ../../hub/model/Library.md#library-br-2-what-is-taken-from-the-library-is-a-link-of-the-page-that-takes-it
[Project-BR-1]: ../../hub/model/Project.md#project-br-1-a-link-names-the-rule-set-by-its-path
[UC-4-R12]: #uc-4-r12-the-pages-of-a-component-and-a-file
[Library-BR-1]: ../../hub/model/Library.md#library-br-1-its-kinds-and-their-defaults-always
[Maxim]: ../../../origins/Maxim.md
[R-UX-3]: ../../../normative/R-UX-3.md
[R-5]: ../../../normative/R-5.md
[Item-BR-2]: ../../hub/model/Item.md#item-br-2-how-far-it-is-implemented
[UC-11]: ../../panel/uc/UC-11.md
