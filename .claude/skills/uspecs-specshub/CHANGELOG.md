# Changelog

The versions of the specification format, `specshub`, that the skill writes, the newest first, each with what a specification has to do. The minor is raised for a new form that no specification breaks, the major for a change that makes specifications fail, once the format is at 1.0; before it, `0.x` raises the minor for both, and makes no promise.

## 0.21

- The index of every folder of a specification is `_index.md`, in place of `README.md`, BR-11: of a product, of the Library and its rule sets and design systems, and of the own rules of a project; a `README.md` is the document of a repository or of its code; run `uspecs.py fix` on the root of the workspace, or of a product specification, which renames each `README.md` of their folders, by `git mv` when git tracks it, rewrites the links that name them in the Markdown files of the workspace, and raises `specshub` from 0.20 to 0.21 in `specshub.yml` and in the frontmatter of each product; GitHub no longer shows the index when a folder is opened
- The name of the index, BR-11: `index:` of `specshub.yml`, optional, `_index.md` by default, or `README.md` for a hub that wants GitHub to show the index of a folder; `uspecs.py` and uspecsui read it from the `specshub.yml` of the hub that holds the specification; `uspecs.py fix` renames the index of every folder to it, with the links; nothing of a specification changes; to keep `README.md`, add `index: README.md` to `specshub.yml` before `uspecs.py fix`
- The checker is `scripts/uspecs.py`, in place of `check.py`, with a command per mode, each with its own options, `check` by default, so that `uspecs.py <path>` checks; the flags are gone: `--fix` is `uspecs.py fix <path>`, `--approve` `approve <path>`, `--skill` `skill`, and `--skill --fix` `skill --fix`, `--metamodel` and `--model` `metamodel <kind>...`, `--index` `index <path> [folder] [--page N]`, `--find` `find <path> <words>`, `--show` `show <path> <id>...`, `--reserve` `reserve <path> <series>... [--remote R]`, `--rules` `rules <path> [id...]`, `--repos` `repos <hub> [name]`, and `--run` `run <hub> [project...] [--base REF]`; `find` and `show` no longer go together; nothing of a specification changes; switch the calls of scripts, of CI, and of the `## Checks` of projects

## 0.20

- A specifications hub, a collection of specifications, the element SpecificationsHub, SpecificationsHub-BR-1 to -BR-3, held by a uspecs workspace: a repository with `.uspecs/specshub.yml`, which names the version of the format, `specshub: "0.20"`, and the paths of its specifications, `products` and `projects`, both required, `[]` for none, each a specification or a folder of them, by default `specs/products` and `specs/projects`; and `.uspecs/repos.yml`, its repositories, mounted in `.repos/`; `check.py` takes its root and checks every specification it names; nothing of a product specification changes; to make one a workspace, move it to `specs/products/<name>/` and write `specshub.yml`
- The specification of a software project, ProjectSpecification-BR-1 to -BR-4, with its Subsystems, Subsystem-BR-1 to -BR-3, and its Issues, Issue-BR-1: `specs/projects/<ID>/<ID>.md`, with its root, a path from the root of the workspace, its scope, its components, its subsystems, its flows, its issues, and what it exposes and uses; a file of a repository is in one project at most; `check.py --repos` lists the repositories, and the folders of one that no project covers
- Deliverables, Deliverable-BR-1 and -BR-2, and what a product runs on, ProductDeliverables-BR-1 and -BR-2: `deliverables` of `specshub.yml`, required, by default `specs/deliverables`, a file per deliverable, with its `kind`, how it is `delivered`, and the projects it is `built_from`; `deliverables.md` at the root of a product, its C2 view, with its flows and its deliverables, which no other file of the product links; each level links the one under it alone, SpecificationsHub-BR-4; add `deliverables: []` to `specshub.yml` of a workspace with none
- The Library, LibrarySpecification-BR-1 to -BR-3: `library:` of `specshub.yml`, optional, one folder, by default `specs/library`, with rule sets, RuleSet-BR-1, in `product-spec-rules/`, `project-spec-rules/`, and `code-rules/`, each rule a heading `### PSR-1: <statement>`, `PJSR-n`, or `CR-n`, with `status`, `when`, `violation`, and `fix`, AgentRule-BR-1 to -BR-4; a product names the collections it takes in `product_spec_rule_sets:` of its `README.md`, a project in `project_spec_rule_sets:` and `code_rule_sets:`, and its own rules are in `spec-rules/` of its folder, and `code-rules/` of a project; `check.py <path> --rules` prints the approved rules that hold for it, `--rules <path> <ID>...` those in full, and `check.py <rule set> --reserve CR` reserves the next number of a collection; nothing of a specification changes
- Design systems in the Library, Shell-BR-4 and DesignSystem-BR-5: `design-systems/<name>/` of the Library, with the files of `design/ds/` of a product, is the shared design system of each product whose shells name it, `- ds: <name>`, in place of its own `design/ds/`; its tokens have a profile per channel of kind `ui` of each such product, and its components link no Origin of a product; nothing of a specification changes; to share a design system, `git mv` `design/ds/` of a product to `design-systems/<name>/` of the Library, add `- ds: <name>` to each of its shells, remove the upstreams of its components, and run `check.py --fix`
- A term of an external glossary, Term-BR-4: the entry of a term may be the link of its heading in `glossary.md` of an ExternalSpec, alone, under the `url` of that ExternalSpec, now also a relative path from the root of the specification to a folder of the same repository; nothing of a specification changes; a term that restates a glossary of a source may link it instead, e.g. the terms of SpecsHub in the glossary of the skill
- The checks of a project, ProjectSpecification-BR-5: `## Checks`, after `## Commands`, a line per check, `` `<command>`: <what it covers> ``, then optionally ``; config `<file>` `` and ``; on `<pattern>`, ...``; a tool of `## Requires` that a check runs names its command, ``- Go, `go`: ...``; `check.py <workspace> --run` runs the checks that the files changed since the default branch trigger, after it finds the commands of the tools on the PATH, and `--run <project>...` all those of a project; nothing of a specification changes; move the commands that every change has to pass from `## Commands` to `## Checks`
- Product renamed ProductSpecification, as ProjectSpecification and LibrarySpecification are named, and Component of a design system renamed DesignComponent, its rules DesignComponent-BR-1 to -BR-4, so that a component is the component of a code base alone, a line of `## Components` of a project; `check.py --metamodel ProductSpecification DesignComponent` in place of `Product` and `Component`; nothing of a specification changes, as no file of one names its element
- The model of SpecsHub is the MetaModel, its folder `metamodel/` in place of `model/`, and `check.py --metamodel` in place of `--model`, which stays as an alias; nothing of a specification changes

## 0.19

- A condition has one form everywhere, UseCase-BR-15: `is`, with values joined by `or`, `is not`, `has` and `has no` for a field of several values, and `all of`, `any of`, or `none of` before a path through a collection; nothing written in the form of 0.18 changes; read the conditions written in words, e.g. "does not have the permission", and write those on a field in the form
- An item that holds only under a setting says so in `applies_when`, SpecificationItem-BR-14: a requirement, a business rule, a use case, or an extension, with a condition on a field, or a sub-bullet each, which all hold, after `status` and `applies_in`; in place of words that say when it holds, e.g. "when the venue lets the guests tip", in its description, its precondition, or the heading of an extension; a ModelElement keeps such words; the overview lists the settings, which `check.py --fix` writes
- Two kinds of grant: an access rule holds entity grants, `EntityGrant`, under `## Entity grants` in place of `## Grants`, with its rules `EntityGrant-BR-n` in place of `Grant-BR-n`, and the condition under which one holds in `when`, EntityGrant-BR-7; a channel holds its channel grants, `ChannelGrant`, under `## Channel grants`, `<Channel>-CG-1`, with `actors` and `when`, which say who may use it at all, in place of its `actors`, ChannelGrant-BR-1 and -BR-2; a channel is used only by the actors of its channel grants, deny by default, so every channel has one at least; a channel grant restricts no data, and an entity grant no channel; an approved channel grant with a `when` has a VerificationCase, BR-5; rename `## Grants` of every access rule to `## Entity grants`, move the condition that a description of a grant says into its `when`, and move the `actors` of every channel into `## Channel grants` with `### <Channel>-CG-1` and its `status` and `actors`
- A condition in the form in the description of an item is checked too, SpecificationItem-BR-15, as in a step: its field, its operator, and its values; run `check.py`, and fix the field, the operator, or the value it reports

## 0.18

- The lifecycle of an Entity is a field, Entity-BR-3: for each Entity with `- states:`, an Enum of its states, named in the words of the business, e.g. `OrderStatus`, a file of its `model/`, unless it has one already, a field of it, e.g. `- status: [`OrderStatus`]`, and `- transitions of status:` in place of `- states:`, with the same transitions; each state of a transition is a value of the Enum, and an Enum with a value that no transition names and no step reaches fails Entity-BR-4; an outcome keeps its state, and names the field only when the Entity has two lifecycles, Outcome-BR-3
- A field that follows from others is `computed by` its rule, Attribute-BR-3: in place of words that say what it is computed from, e.g. `total: decimal, 2 decimal places, the sum of its lines`, a BusinessRule of its element or in `normative/` that says it, and `computed by [Order-BR-1]` after the type; no outcome names it; read each field whose words say how it is computed
- A decision table may be read by its first row, the bullet "The first row that matches gives the outcome" under it; a cell over a collection starts with `all`, `any`, or `none`; the table of a rule that a field is `computed by` is checked by the tool, BusinessRule-BR-4: its column `→` is the field, each cell a value of a field, and every case of its conditions a row; a state that a row gives is reached, Entity-BR-4, and is in the state flow of the overview, which `check.py --fix` writes

## 0.17

- The constraints are requirements: each ArchitectureConstraint and UIUXConstraint of `constraints/` becomes a ProductRequirement in `normative/`, in a group `## Architecture: …` or `## UI and UX: …` of `normative/README.md`, in the series `R-ARCH` or `R-UX`, its number from `check.py --reserve R-ARCH <n> R-UX <m>` in the order of the old IDs, the ID of its source kept in its `part`, and its `channels` kept, now a field of ProductRequirement; a step that names one in its text cites it, e.g. `([R-ARCH-4])`; `git mv` each file, rename its title, remove `constraints/`, and run `check.py --fix`, which writes the links to them
- A requirement states what the product does or is, and is worded as a restriction only where its source states one, Requirement-BR-4; it states what an Origin imposes or the product needs, never a choice of design of the team, Requirement-BR-3, as ArchitectureConstraint-BR-1 did; one on the architecture or on the UI and UX of the product as a whole is in `normative/` though one use case needs it, Requirement-BR-1; read the name and the description of each requirement moved against them
- Knowledge in a folder of its own, `knowledge/`, titled Knowledge, after `model/` and before `normative/`, now titled Rules and requirements: `git mv` each `KB-*.md` of `normative/` to `knowledge/`, with the headers of its groups and its rows, retitle `normative/README.md`, and run `check.py --fix`, which writes the sentences of the two README.md, their rows, and the links; Knowledge is no Normative item, and still applies at the use cases, the paths, the steps, and the requirements that rely on it
- A Review says its method, `- method: inspection`, `analysis`, or `demonstration`, after its status, VerificationMethod, as a Scenario is the method test; add it to every Review
- Three levels of groups, a `####` within a `###`, Group-BR-1; nothing to change in a specification
- The glossary comes first among the collections of the Product, as the root `README.md` lists it; nothing to change in a specification

## 0.16

- Groups: the README.md of a folder of items, a Grouped, groups its items, when the person asks, under headers, `## Name: description`, and `###` within one, each with the table of its items, which `check.py --fix` writes from the rows the person places; the items in no group are under `## Items`, or `## Ungrouped` once the folder has a group; a group is shown by its name, and addressed by it in kebab-case, unique in its folder, Group-BR-3; a folder holds groups or subfolders, not both, Grouped-BR-3; Grouped, Group, Grouped-BR-1 to 3, Group-BR-1 to 3
- Every collection whose items are files of its folder is a Grouped, and may hold subfolders when the person asks, BR-25: of the Product, `origins`, `goals`, `actors`, `channels`, `variations`, `model`, `normative`, `constraints`, `journeys`, and `verification`; of a Context, `model`, `uc`, and `verification`; of a DesignSystem, `components`; of a UIDesign, `ic`
- `check.py --index` prints every folder of items with its groups and counts, and `--index <path>` the rows of a folder or a group, 100 a page with `--page`; an agent lists the files of a folder so; the checker notes a folder of more than 1000 items
- The index of a folder of several types is one table with a column Type, in place of a section per type, `## Rules`, `## Requirements`, and so on; a `.feature` file is a Feature, a row of the index of its `verification/`, no longer an entry of `## Contents`; run `check.py --fix`, which writes them
- Normative and Verification are no types any more, Constraint is abstract, the type of an ArchitectureConstraint and of a UIUXConstraint, and Model is a `Grouped<ModelElement>`; nothing to change in a specification
- A topic folder stays a subfolder; to fold it into a group when the person asks, move its files up with `git mv`, remove its README.md, and add to the README.md of its parent `## <its title>: <its sentence>`, with a row per item, e.g. `| [BR-3] |`, a topic within a topic as a `###`; then run `check.py --fix`

## 0.15

- A glossary, optional, `glossary: Glossary` of the Product, `glossary.md` beside the root `README.md`: the important terms that the model does not define, a `##` per section, `## Product` first, then a context each, by its ID, Glossary-BR-1, and a `###` per Term, which is no item; its entry is a definition with where it comes from, the link of the item that the term names otherwise, or a `// TODO`, Term-BR-1; a term with the name of a LanguageItem is an error, Term-BR-2, and so is a link to a heading of the glossary that does not exist, Glossary-BR-2; a term that a use case reads or writes is a ModelElement, Term-BR-3 and BR-8; nothing to migrate

## 0.14

- Named drawings of an interaction context: for a place that shows otherwise in some situations, a named drawing for each under `## Drawing`, two or more, a `###` with its name and its `html` block, the first the one its page opens at, InteractionContext-BR-6; the parts are one list for all of them, InteractionContext-BR-4; the page of the anatomy switches the drawing, as it does the theme and the layout, and opens the one named after `#`; nothing to migrate
- `uses: Component*` of a Component, the components that its script draws inside it, Component-BR-4, checked by the tool where the script writes the tag in the code of the component; add `uses` to each component that draws another, the tool names those it finds, and those drawn through a helper are yours
- Icons by their names: `assets.css` names the glyphs of an icon font, `--icon-<name>: <code point>;`, and an attribute `icon` names an icon, or two drawn one over the other, DesignSystem-BR-4; replace the code points of icons in the drawings and the scripts with names
- No custom element of a drawing takes `title`, which the browser shows as a tooltip over all of it, hiding the tip of the anatomy, InteractionContext-BR-3; rename such an attribute, e.g. `heading`, in the drawings and the script of its component
- A layout is by the kind of device or by a range of widths, e.g. `desktop, laptop`; a drawing shows the text of the product as the product shows it, which the rules of the writing of the specification do not reach; run `check.py --fix`, which writes the viewer and the `## Contents` of the design systems

## 0.13

- A condition on one field, in the precondition, the guarantees, or a step of a use case: the element linked, the field after a dot, and the value in backticks after `is`, e.g. "[`Article`].available is `false`"; the field is one of the element, and the value one that the field holds, UseCase-BR-15, now checked in the steps too; the values that the rule takes are those of a ValueObject too, and `true` and `false` of a field of type `bool`; nothing to change

## 0.12

- `assets.css` of a design system may link a font where it is published, an `@import` of its stylesheet first, e.g. a face of Google Fonts, besides the fonts and the images it embeds; with no network, a page draws in the next faces of the token; nothing to migrate

## 0.11

- A folder `.specshub/` holds what the checker writes for readers, where they need it, and the checker reads none of it, as it reads no `.overview.md`; the viewer of the anatomy moves into the one of the shared design system, `design/ds/.specshub/anatomy.css` and `anatomy.js`; run `check.py --fix`, which writes it and the pages that link it, and remove `design/.anatomy/`

## 0.10

- The viewer of the pages of the anatomy in a dot-folder of the design, `design/.anatomy/viewer.css` and `viewer.js`, which `check.py --fix` writes from the skill, as it writes `.overview.md`, and every page links, in place of a copy in each page, UIDesign-BR-2; run `check.py --fix`, which writes it and the pages that link it

## 0.9

- Themes and layouts of a channel: `themes` and `layouts` of a Shell, optional, e.g. `light, dark` and `tablet, phone`, Shell-BR-3; the tokens get the modifiers `theme` and `layout`, with a context per theme and per layout that the shells name, after `profile` in `resolutionOrder`, Token-BR-1; `components.css` arranges a component per layout by `[data-layout]`
- `start` of a Shell is optional, while the place where its channel starts is not designed; the description of the shell names it
- In a design system of two or more channels, the tag of a component of one channel names it, e.g. `pos-`, Component-BR-2
- `assets.css` of the design system, optional: the fonts and the images of the components, such as an icon font, embedded as data URIs; the pages link it before the tokens
- A design system per channel, `<Channel>/ds/`, with the components that its channel alone draws, and their styles, scripts, and assets; the shared one moves up to `design/ds/`, as it is no channel, and `channels/` holds a folder per channel only: the tokens, the foundations, and the components of a role that two or more channels have, Component-BR-3; a page loads the shared one, then the one of its channel, whose scripts may use what the shared one defines; move `channels/ds/` to `design/ds/`, and run `check.py --fix`, which rewrites the links of the pages
- The interaction contexts of a channel in `<Channel>/ic/`, with their anatomy; `Shell.md` and `index.html` stay at the root of the channel; move each `<ID>.md` into `ic/`, and run `check.py --fix`, which writes the pages there and removes the old ones
- A component of a channel is qualified by its channel, e.g. `` [`TableQR/BillLines`] ``, and shares its namespace with the shell and the interaction contexts: the component of the frame is `Frame`; the tags of the components of a channel start with one name of it, e.g. `tqr-`, and those of the shared ones with none of these names, Component-BR-2, now checked by the tool

## 0.8

- The kind of a Channel, `kind`, required: `ui`, `api`, or `cli`; write it after the `status` of each channel
- The design of the product, `design/`, optional: `channels/` with the design system, `ds/`, its Tokens in `tokens.resolver.json`, a resolver document of the Design Tokens Format with a profile per channel of kind `ui`, its styles in `components.css`, its custom elements in `components.js`, and its Components in `components/`; and a folder per channel of kind `ui`, with its Shell and its InteractionContexts, each with `## Drawing` and `## Parts`
- DesignItems, the Shell, the InteractionContext, and the Component, are named by PascalCase IDs, linked by their qualified IDs in backticks, e.g. `` [`TableQR/Bill`] ``, and traced from Origins; an InteractionContext supports steps of use cases, the link "supported by" of Tracing; no item of the PRD links one, Design-BR-1
- `check.py --fix` writes `tokens.css` and, next to each interaction context, its anatomy, `<ID>.html`, and the navigation map of each channel, `index.html`, which open from a file with no server

## 0.7

- Grants in place of restrictions: the lines of an access rule are grants, Grant, under `## Grants`; a Role that a grant names may do only what its grants cover, and a Role that no grant names is unrestricted; rewrite each line as the grant of what the actor may do, and leave out of it what the line forbade
- The scope of a grant: `all`, contexts, entity groups, Entities, and fields, one after a dot, or two or more in parentheses after a dot; `except` leaves parts of `all` or of contexts out, Grant-BR-1
- A default grant, over `all` or contexts, is cited nowhere; a narrow grant is cited at the requests it enables; every request of a restricted actor is covered by a grant, Grant-BR-2; remove the citations of default grants from the steps
- A narrow grant that another grant of the actor covers is an error, Grant-BR-3; a word in backticks in the description of a grant is a value or a state of an Entity it links, Grant-BR-4; the description of a grant is optional, for a condition or a nuance
- The glossary, `## Glossary` of `model/README.md`, in place of `## Terms`, with the words of access

## 0.6

The first numbered version, with the changes of the format that came before it:

- Access rules, role groups, and entity groups: AccessRule, its lines with actors, entities, and operations, cited at the requests they govern, AccessLine-BR-2; RoleGroup; EntityGroup
- An outcome `new` when it creates its Entity, and `deleted` when it deletes it, Outcome-BR-5: an outcome that moves into a state that no transition enters gets `new`
- An outcome may name the fields it writes, Outcome-BR-4
- One `Manage` use case for the records of an Entity, UseCase-BR-19
- The Lookup, decision tables, and formulas
- Inline ValueObjects, documents, and `kept_as` of a Role, Role-BR-3
- A value of a field in a guarantee, UseCase-BR-15
- Variants, and `applies_in` on items, actors, and contexts
- The version of the format in the frontmatter of the root `README.md`, BR-29
