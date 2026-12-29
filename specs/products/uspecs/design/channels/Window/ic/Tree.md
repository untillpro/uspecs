# Tree

The tree of the side bar, where the analyst finds and picks what to read: the hub whole, its line with its name, the folder of its repository, and Collapse all; its sections, from what a product reads to what is technical, Products, Library, Deliverables, and Projects, each a head that folds; under Products a row per product, which opens to its collections, with no switch of a product shown; in a model, what an entity owns is under it, and opens and closes with it; the Library, always shown, with its design systems, each opening to its components, then its rule sets by kind, of products, of projects, and of code, each kind with its `default`, which holds for all, shown empty while it does not exist; a search by names or by contents, Starred only, or a workset of the hub narrows every section, in place, the search finding the folders and the files of the Scope of each project too, each once, under the part that holds it, or under its Architecture, before its parts, when no part holds it, and, by contents, their lines that match, each opening its file at the line; Projects a row per repository, its projects under it, one with no project greyed; a pick opens the page of an item, a group, a product, a deliverable, a repository, a project, a rule, a design system, or a component of one.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
  - [Maxim]
- status: approved
- supports: [UC-4-1], [UC-4-2], [UC-4-1a1], [UC-4-1d1], [UC-4-1f1], [UC-5-1], [UC-5-2], [UC-5-1a1], [UC-5-1b1], [UC-9-1], [UC-9-2], [UC-9-1a1], [UC-10-1], [UC-10-2], [UC-10-1a1], [UC-10-1b1], [UC-10-1c1], [UC-10-1d1], [UC-20-1a1]
- leads_to: [`Window/Item`], [`Window/Collection`], [`Window/Model`], [`Window/Product`], [`Window/File`], [`Window/DesignSystem`]

## Drawing

### Collapsed

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="Library" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library | preview" active="Library" crumbs="uspecs; Library"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Library" file="specs/library/_index.md:1" item="" name="Library" description="What the product uspecs and the projects of uspecs share, each taking what it names: the design system of the window of uspecsui, and the rules of their code." fields="Folder | specs/library, as library: of hub.yml names it"></win-item-header>
  <win-item-body blocks="table | Design system / Profiles / Named by | uspecs / Window / the design of Window of uspecs; table | Rule set / Kind / Rules / Applies to | default / Code rule set / 1 / all projects | python / Code rule set / 3 / {uspecs3}"></win-item-body>
</win-frame>
```

### A model

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="Group" hover="Product" closed="Library; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | v; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | v | Contexts | |; 3 | > | agents | |; 3 | > | browse | |; 3 | v | hub | |; 4 | v | Model | | 16; 5 | VO | Component | | approved | -; 5 | E | Hub | | approved | v; 6 | E | Deliverable | | approved | -; 6 | E | Library | | approved | -; 6 | E | Product | | approved | v; 7 | E | Group | | approved | -; 7 | E | Item | | approved | -; 7 | VO | FormatError | Format error | approved | -; 6 | E | Project | | approved | v; 7 | VO | Subsystem | | approved | -; 5 | VO | OpenQuestion | Open question | approved | -; 5 | E | RuleSet | | approved | v; 6 | VO | Rule | | approved | -; 5 | VO | Term | Term | approved | -; 4 | > | Use cases | |; 4 | > | Verification | |; 3 | > | manage | |; 3 | > | panel | |; 3 | > | worksets | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 0 | section | Projects | | 4"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs; E | Group | preview" active="Group" crumbs="uspecs; Contexts; hub; Model; Group"></win-editor-tabs>
  <win-item-header kind="E" kind-name="Entity" place="CTX | hub" product="uspecs" file="specs/products/uspecs/contexts/hub/model/Group.md:1" item="Group" status="approved" description="A group of the items of a product, as the tree shows it: a collection, such as actors/, a topic, such as actors/guests/, or a Context, with its collections."></win-item-header>
</win-frame>
```

### A rule

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="CR-2" closed="Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | v; 3 | fv | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library; CR | python/CR-2 | preview" active="python/CR-2" crumbs="uspecs; Library; Code rule sets; python; Scripts; CR-2"></win-editor-tabs>
  <win-item-header kind="CR" kind-name="Code rule" place="RS | python" product="Library" file="specs/library/code-rules/python/scripts.md:14" item="python/CR-2" name="All text is UTF-8, explicitly" status="approved" description="Every file opened, the standard streams, every subprocess, and every transport read and write UTF-8, said in the call, as the default encoding of Windows is not UTF-8." fields="When | opening a file, running a subprocess, or printing; Applies to | {uspecs3}"></win-item-header>
  <win-item-body blocks="p | Violation; ul | `open(path)` with no `encoding`, or `subprocess.run(..., text=True)` with no `encoding`; p | Fix; ul | `encoding=&quot;utf-8&quot;` in the call, and the standard streams reconfigured to UTF-8 in `main`"></win-item-body>
</win-frame>
```

### An empty default

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="RS-psr default" closed="Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library; RS | product-spec-rules/default | preview" active="product-spec-rules/default" crumbs="uspecs; Library; Product specification rule sets; default"></win-editor-tabs>
  <win-item-header kind="RS" kind-name="Product specification rule set" product="Library" file="specs/library/product-spec-rules/default/, not yet" item="default" name="empty" description="The rules that hold for every product specification of the hub, with nothing named: none yet." fields="Applies to | all products; Rules | none"></win-item-header>
  <win-item-body blocks="p | Its first rule makes it: a file of a topic, `specs/library/product-spec-rules/default/&lt;topic&gt;.md`, titled `# &lt;topic&gt;`, then `## Rules` and `### PSR-1: &lt;statement&gt;` with its status, when, violation, and fix, then the checker, which writes its index. A rule that does not hold for every product goes in a rule set of its own name, which the products it holds for name."></win-item-body>
</win-frame>
```

### A component of the Library

```html
<win-frame hub="shop" questions="0" problems="0" stats="1 product · 42 items · 2 rules · 0 format errors · 0 open questions">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="Button" closed="Products; Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | >; 0 | section | Library | | 2; 1 | s | Design systems | | 1; 2 | DS | brand | the look of the shop | approved | v; 3 | CMP | Badge | Badge | approved; 3 | CMP | Button | Button | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 1; 2 | RS | default | | 2 | >"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library; CMP | brand/Button | preview" active="brand/Button" crumbs="shop; Library; Design systems; brand; Button"></win-editor-tabs>
  <win-item-header kind="CMP" kind-name="Component" place="DS | brand" product="Library" file="specs/library/design-systems/brand/components/Button.md:1" item="brand/Button" name="Button" status="approved" description="A button that does one thing, its label a verb." fields="tag | brand-button"></win-item-header>
  <win-page-section heading="Drawing" count="2">
    <win-drawing drawings="Checkout · Open; Menu" themes="light; dark" zoom="100" from="Checkout, Open, of shop places it, from design-systems/brand and design/channels/Web/ds, profile Web"></win-drawing>
  </win-page-section>
</win-frame>
```

### A project

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs3" closed="Library" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | v; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs; PRJ | uspecs3 | preview" active="uspecs3" crumbs="uspecs; Projects; uspecs; uspecs3"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/uspecs3/uspecs3.md:1" item="uspecs3" description="The plugin specshub-alpha of Claude Code and Codex, with the skill it publishes, uspecs-specshub: the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill." fields="Repository | {uspecs}; Root | ./; URL | {https://github.com/untillpro/uspecs}; Stack | Python, Markdown; Owner | Maxim; Code rule sets | {python}, with {default}, which holds for every project"></win-item-header>
  <win-page-sections sections="Parts | 7; Requires | 2; Checks | 4; Rules | 0"></win-page-sections>
  <win-page-section heading="Parts" count="7" collapsed>
    <win-item-body blocks="ul | Checker: `uspecs.py` and its modules | Example: a specifications hub that every change is checked on | Format: how a specification is written in files | MetaModel: the types of SpecsHub | Plugin: the manifest of the plugin and of the marketplace | Procedures: what the agent does | Tests: `uspecs.py reserve` against bare remotes"></win-item-body>
  </win-page-section>
  <win-page-section heading="Requires" count="2" collapsed>
    <win-item-body blocks="ul | uv, `uv`: runs `uspecs.py` and the tests, the version of Python in the header of each script | Pyright: run by `uspecs.py skill` through `uvx`"></win-item-body>
  </win-page-section>
  <win-page-section heading="Checks" count="4" collapsed>
    <win-item-body blocks="ul | `uspecs.py skill`: the rules of the skill against its checks, the links of its files, and Pyright on its scripts | `uspecs.py` on the example: a specifications hub that every change of the skill is checked on | `uspecs.py .`: the specifications of this specifications hub, against the skill as it is now | `test_reserve.py`: `uspecs.py reserve` against bare remotes of its own"></win-item-body>
  </win-page-section>
  <win-page-section heading="Rules" count="0">
    <win-item-body blocks="p | Library rule sets:; ul | {code-rules/default}: 1 rule, holds for every project | {code-rules/python}: 3 rules, named by the project; p | Its own: none. A rule of its own goes in `specs/projects/uspecs3/code-rules/&lt;topic&gt;.md`."></win-item-body>
  </win-page-section>
</win-frame>
```

### A repository

```html
<win-frame hub="shop" questions="0" problems="0" stats="1 product · 42 items · 1 deliverable · 3 projects · 4 rules · 0 format errors · 0 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="shop" selected="repository kitchen" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | shop | | 42 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | ordering | server | approved; 0 | section | Projects | | 3; 1 | rv | kitchen | | 2; 2 | PRJ | kitchen-devops | | | >; 2 | PRJ | kitchen-web | | | >; 1 | r | payments | |; 1 | r> | shop | | 1; 2 | PRJ | ordering-backend | | | >"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | ordering-backend; repository | kitchen | preview" active="kitchen" crumbs="shop; Projects; kitchen"></win-editor-tabs>
  <win-item-header kind="repository" kind-name="Repository" file=".specshub/repos.yml" item="kitchen" fields="URL | {https://github.com/acme/kitchen}; Default branch | main"></win-item-header>
  <win-page-section heading="Projects" count="2">
    <win-item-body blocks="ul | {kitchen-devops}: Releases the screen of the kitchen. | {kitchen-web}: The screen that shows the kitchen what to cook."></win-item-body>
  </win-page-section>
</win-frame>
```

### A project opened

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs3" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | v; 3 | pv | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | pv | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecs3 | preview" active="uspecs3" crumbs="uspecs; Projects; uspecs; uspecs3; Scope"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/uspecs3/uspecs3.md:10" item="uspecs3" description="The plugin specshub-alpha of Claude Code and Codex, with the skill it publishes, uspecs-specshub: the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill." fields="Repository | {uspecs}; Root | ./; URL | {https://github.com/untillpro/uspecs}; Stack | Python, Markdown; Owner | Maxim; Code rule sets | {python}, with {default}, which holds for every project"></win-item-header>
  <win-page-sections sections="Parts | 7; Scope | 2; Rules | 0"></win-page-sections>
  <win-page-section heading="Parts" count="7" collapsed>
    <win-item-body blocks="p | The project as its root subsystem: its components and its subsystems together, by name, a line each."></win-item-body>
  </win-page-section>
  <win-page-section heading="Scope" count="2">
    <win-item-body blocks="p | The files of the project: under its root, `./`, those its patterns take, as a `.gitignore` reads them, and none that Git ignores.; ul | `/.claude/` | `/projects/uspecs/`"></win-item-body>
  </win-page-section>
  <win-page-section heading="Rules" count="0" collapsed>
    <win-item-body blocks="p | No rules of its own; it takes `code-rules/default` and `code-rules/python` from the Library."></win-item-body>
  </win-page-section>
</win-frame>
```

### Own rules

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="CR uspecsui/CR-1" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | v; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | pv | Rules | | 1; 4 | fv | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; CR | uspecsui/CR-1 | preview" active="uspecsui/CR-1" crumbs="uspecs; Projects; uspecs; uspecsui; Rules; Threads; CR-1"></win-editor-tabs>
  <win-item-header kind="CR" kind-name="Code rule" place="PRJ | uspecsui" file="specs/projects/uspecsui/code-rules/threads.md:5" item="uspecsui/CR-1" name="The UI thread reads no file" status="draft" description="Made up for this drawing, uspecsui has no rules of its own: a rule of the code rule set of the project alone, in its folder code-rules, which no other project takes." fields="When | reading a specification or a setting from the window; Applies to | {uspecsui}"></win-item-header>
  <win-item-body blocks="p | Violation; ul | `std::fs::read` called in a handler of the window; p | Fix; ul | the read moved to the hub, off the UI thread, its result sent back"></win-item-body>
</win-frame>
```

### The page of the Architecture

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="part uspecsui Architecture" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; PRJ | uspecsui: Architecture | preview" active="uspecsui: Architecture" crumbs="uspecs; Projects; uspecs; uspecsui; Architecture"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Architecture" file="specs/projects/uspecsui/uspecsui.md:26" item="uspecsui" name="Architecture" description="The project as its root subsystem, the C3 view of C4 for whoever develops it: its components, its subsystems, and the flows between them, and the projects and systems it uses."></win-item-header>
  <win-page-sections sections="Parts | 6; Flows; Uses | 3"></win-page-sections>
  <win-page-section heading="Parts" count="6" collapsed>
    <win-item-body blocks="ul | App, `src/app/`: the window, its tree, tabs, pages, panel, menus, and worksets | Hub, `src/hub.rs`, `src/watch.rs`: the products of a folder, read off the UI thread, and read again when their files change | Installer, `install/`: installs the alpha on Windows and on macOS | Launcher, `npm/`, `scripts/`: the npm package, its launcher, and the staging of its app | Model, `crates/uspecs-model/`: reads a specification into its model, its items and their links, checked against `uspecs.py` by `tests/parity.rs` | State, `src/state.rs`, `src/settings.rs`: what the app keeps between runs, and what the person chooses"></win-item-body>
  </win-page-section>
  <win-page-section heading="Flows">
    <win-item-body blocks="p | Made up for this drawing, uspecsui has no `## Flows` yet: its Mermaid `flowchart TD`, drawn; a node a component, the neighbour uspecs3 dashed."></win-item-body>
    <svg class="flows" viewBox="0 0 560 250" role="img" aria-label="Flows of uspecsui, made up for this drawing">
      <defs><marker id="arrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 8 4 0 8Z"/></marker></defs>
      <g class="node"><rect x="200" y="8" width="120" height="32" rx="2"/><text x="260" y="29">Launcher</text></g>
      <g class="node"><rect x="200" y="78" width="120" height="32" rx="2"/><text x="260" y="99">App</text></g>
      <g class="node"><rect x="40" y="148" width="120" height="32" rx="2"/><text x="100" y="169">State</text></g>
      <g class="node"><rect x="200" y="148" width="120" height="32" rx="2"/><text x="260" y="169">Hub</text></g>
      <g class="node"><rect x="200" y="210" width="120" height="32" rx="2"/><text x="260" y="231">Model</text></g>
      <g class="node neighbour"><rect x="400" y="210" width="120" height="32" rx="2"/><text x="460" y="231">uspecs3</text></g>
      <g class="edge"><path d="M260 40V76"/><text x="268" y="62">starts</text></g>
      <g class="edge"><path d="M245 110V146"/><text x="170" y="132">a folder</text></g>
      <g class="edge"><path d="M275 146V112"/><text x="283" y="132">products, changes</text></g>
      <g class="edge"><path d="M200 100C130 100 100 120 100 146"/><text x="96" y="94">what is kept</text></g>
      <g class="edge"><path d="M260 180V208"/><text x="268" y="198">files</text></g>
      <g class="edge"><path d="M320 226H398"/><text x="330" y="219">parity</text></g>
    </svg>
  </win-page-section>
  <win-page-section heading="Uses" count="3" collapsed>
    <win-item-body blocks="ul | {uspecs3}: `uspecs.py`, which the parity test runs | Npm, external: the latest version of the package | Git, external: the remote of a folder, for Open on Remote"></win-item-body>
  </win-page-section>
</win-frame>
```

### Format errors of the hub

```html
<win-frame hub="uspecs" questions="2" problems="2" panel="Format errors" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 2 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs" closed="Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | > | 2/1; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | > | 0/1; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs | preview" active="uspecs" crumbs="uspecs"></win-editor-tabs>
  <win-item-header kind="PRD" kind-name="Product" file="specs/products/uspecs/_index.md:1" item="uspecs" description="The two format errors are made up for these drawings, the hub has none; the open questions are those of G-4 and R-6."></win-item-header>
  <win-panel tab="Format errors" data-problems="uspecs › contexts/browse/uc/UC-4.md:41 | ActionStep-BR-11 | the outcome Tab is not linked in the sentence of the step; uspecs3 › uspecs3.md:36 | Subsystem-BR-3 | the component Tests says only what its name and its folder say" data-questions="uspecs | Q-1 | G-4 | high | gap | Maxim | Which of the chat, the terminal, and voice input comes first?; uspecs | Q-2 | R-6 | medium | ambiguity | Maxim | Does the speech become text on the machine, in the cloud, or both?"></win-panel>
</win-frame>
```

### Format errors of a product

```html
<win-frame hub="uspecs" questions="2" problems="2" panel="Format errors" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 2 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs" closed="Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | > | 2/1; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | > | 0/1; 3 | p> | Architecture | | 7; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Format | how a specification is written |; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Tests | uspecs.py reserve |; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs | preview" active="uspecs" crumbs="uspecs"></win-editor-tabs>
  <win-item-header kind="PRD" kind-name="Product" file="specs/products/uspecs/_index.md:1" item="uspecs" description="The two format errors are made up for these drawings, the hub has none; the open questions are those of G-4 and R-6."></win-item-header>
  <win-panel tab="Format errors" data-filter-problems="uspecs › " data-problems="uspecs › contexts/browse/uc/UC-4.md:41 | ActionStep-BR-11 | the outcome Tab is not linked in the sentence of the step; uspecs3 › uspecs3.md:36 | Subsystem-BR-3 | the component Tests says only what its name and its folder say" data-questions="uspecs | Q-1 | G-4 | high | gap | Maxim | Which of the chat, the terminal, and voice input comes first?; uspecs | Q-2 | R-6 | medium | ambiguity | Maxim | Does the speech become text on the machine, in the cloud, or both?"></win-panel>
</win-frame>
```

### A workset of the hub

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" active="Viewer" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="UC-10" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 2 | v; 2 | v | Contexts | | 2; 3 | v | worksets | | 2; 4 | v | Use cases | | 2; 5 | UC | UC-9 | Star an item | approved implemented; 5 | UC | UC-10 | Manage the worksets | approved partly; 0 | section | Library | | 1; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 1; 1 | rv | uspecs | | 1; 2 | PRJ | uspecsui | | | >; 3 | p> | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1; 4 | f> | Threads | | 1; 5 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs; UC | UC-10 | preview" active="UC-10" crumbs="uspecs; Contexts; worksets; Use cases; UC-10"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | worksets" product="uspecs" file="specs/products/uspecs/contexts/worksets/uc/UC-10.md:1" item="UC-10" name="Manage the worksets" status="approved" progress="partly" progress-count="4 of 6 Scenarios implemented" description="The analyst shows, makes, changes, and deletes the worksets of the hub, each of any product, deliverable, project, or the Library; today of a specification."></win-item-header>
</win-frame>
```

### Searched by names

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search mode="Names" text="uspecs3"></win-spec-search>
  <win-spec-tree hub="uspecs" match="uspecs3" selected="uspecs3" rows="0 | section | Projects | | 2; 1 | rv | uspecs | | 2; 2 | PRJ | uspecs3 | |; 2 | PRJ | uspecs3-devops | |"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecs3 | preview" active="uspecs3" crumbs="uspecs; Projects; uspecs; uspecs3"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/uspecs3/uspecs3.md:1" item="uspecs3" description="The plugin specshub-alpha of Claude Code and Codex, with the skill it publishes, uspecs-specshub: the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill." fields="Repository | {uspecs}; Root | ./; URL | {https://github.com/untillpro/uspecs}; Stack | Python, Markdown; Owner | Maxim; Code rule sets | {python}, with {default}, which holds for every project"></win-item-header>
</win-frame>
```

### Searched files

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search mode="Contents" text="file_line" count="0 in 0 items · 5 in 3 files"></win-spec-search>
  <win-spec-tree hub="uspecs" match="file_line" selected="src/app/hubtree.rs" rows="0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | SUB | App | the window | | v; 5 | CMP | Pages | the page of the active tab | | v; 6 | file | src/app/files.rs | |; 7 | hit | 328 | let wanted = state.file_line.read().clone(); 7 | hit | 331 | let mut at = state.file_line; 5 | CMP | Tree | the products, the Library, the projects | | v; 6 | file | src/app/hubtree.rs | |; 7 | hit | 787 | let mut at = state.file_line; 5 | CMP | Window | the window, its tabs and bars | | v; 6 | file | src/app/mod.rs | |; 7 | hit | 248 | file_line: Signal&lt;Option&lt;(String, usize, String)&gt;&gt;,; 7 | hit | 850 | file_line,"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; file | uspecsui: src/app/hubtree.rs | preview" active="uspecsui: src/app/hubtree.rs" crumbs="uspecs; Projects; uspecs; uspecsui; Architecture; App; Tree; hubtree.rs"></win-editor-tabs>
  <win-item-header kind="file" kind-name="File" place="PRJ | uspecsui" file="projects/rust/uspecsui/src/app/hubtree.rs" item="src/app/hubtree.rs" fields="Component | Tree; Size | 33 KB"></win-item-header>
  <win-file-view first="785" text="            onclick: move |event| {\n                let mut at = state.file_line;\n                at.set(Some((page.clone(), number, text.clone())));\n                state.click(&amp;event, Page::Hub(page.clone()));\n            },"></win-file-view>
</win-frame>
```

### Searching by contents

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search mode="Contents" text="file_lines" count="0 in 0 items · 5 in 3 files" busy></win-spec-search>
  <win-spec-tree hub="uspecs" match="file_line" selected="src/app/hubtree.rs" rows="0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | SUB | App | the window | | v; 5 | CMP | Pages | the page of the active tab | | v; 6 | file | src/app/files.rs | |; 7 | hit | 328 | let wanted = state.file_line.read().clone(); 7 | hit | 331 | let mut at = state.file_line; 5 | CMP | Tree | the products, the Library, the projects | | v; 6 | file | src/app/hubtree.rs | |; 7 | hit | 787 | let mut at = state.file_line; 5 | CMP | Window | the window, its tabs and bars | | v; 6 | file | src/app/mod.rs | |; 7 | hit | 248 | file_line: Signal&lt;Option&lt;(String, usize, String)&gt;&gt;,; 7 | hit | 850 | file_line,"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; file | uspecsui: src/app/hubtree.rs | preview" active="uspecsui: src/app/hubtree.rs" crumbs="uspecs; Projects; uspecs; uspecsui; Architecture; App; Tree; hubtree.rs"></win-editor-tabs>
  <win-item-header kind="file" kind-name="File" place="PRJ | uspecsui" file="projects/rust/uspecsui/src/app/hubtree.rs" item="src/app/hubtree.rs" fields="Component | Tree; Size | 33 KB"></win-item-header>
</win-frame>
```

### Parts opened

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="Hub" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window | | >; 4 | CMP | Hub | the products of a folder | | v; 5 | file | src/hub.rs | |; 5 | file | src/watch.rs | |; 5 | file | src/workspace.rs | |; 4 | CMP | Installer | Windows and macOS | | >; 4 | CMP | Launcher | the npm package | | >; 4 | CMP | Model | reads a specification | | >; 4 | CMP | State | kept between runs | | >; 3 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; CMP | uspecsui: Hub | preview" active="uspecsui: Hub" crumbs="uspecs; Projects; uspecs; uspecsui; Architecture; Hub"></win-editor-tabs>
  <win-item-header kind="CMP" kind-name="Component" place="PRJ | uspecsui" file="specs/projects/uspecsui/uspecsui.md:32" item="Hub" description="The products of a folder, or of the specifications hub it is in, with its Library, its deliverables, and its projects, read off the UI thread, and read again when their files change." fields="Project | uspecsui; Subsystem | the root; Paths | `src/hub.rs`, `src/watch.rs`, `src/workspace.rs`"></win-item-header>
</win-frame>
```

### The page of Scope

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; PRJ | uspecsui: Scope | preview" active="uspecsui: Scope" crumbs="uspecs; Projects; uspecs; uspecsui; Scope"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" place="PRJ | uspecsui" file="specs/projects/uspecsui/uspecsui.md:1" item="Scope" description="Under its root, projects/rust/uspecsui/, what its patterns take, as a .gitignore reads them; the tree shows its folders under the components whose paths name them, and the files at its root under the project." fields="Root | projects/rust/uspecsui/, no patterns, the root whole"></win-item-header>
</win-frame>
```

### Collapse on a row

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" hover="uspecsui" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | >; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | Installer | Windows and macOS |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Model | reads a specification |; 4 | CMP | State | kept between runs |; 3 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; PRJ | uspecsui: Scope | preview" active="uspecsui: Scope" crumbs="uspecs; Projects; uspecs; uspecsui; Scope"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" place="PRJ | uspecsui" file="specs/projects/uspecsui/uspecsui.md:1" item="Scope" description="Under its root, projects/rust/uspecsui/, what its patterns take, as a .gitignore reads them; the tree shows its folders under the components whose paths name them, and the files at its root under the project." fields="Root | projects/rust/uspecsui/, no patterns, the root whole"></win-item-header>
</win-frame>
```

### Starred only in the hub

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 format errors · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2" starred></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="python" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 1 | v; 2 | v | Contexts | | 1; 3 | v | worksets | | 1; 4 | v | Use cases | | 1; 5 | UC | UC-9 | Star an item | approved implemented; 0 | section | Library | | 1; 1 | s | Code rule sets | | 1; 2 | RS | python | | 3 | v; 3 | fv | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | fv | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 1 | s | Origins | | 1; 2 | SH | Maxim | | approved; 0 | section | Projects | | 4 | *; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs2-devops | |; 2 | PRJ | uspecs3 | | | v; 3 | p> | Architecture | | 7; 3 | p> | Rules | | 0; 2 | PRJ | uspecs3-devops | |; 2 | PRJ | uspecsui | | | v; 3 | p> | Architecture | | 6; 3 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="RS | code-rules/python | preview" active="code-rules/python" crumbs="uspecs; Library; Code rule sets; python"></win-editor-tabs>
  <win-item-header kind="RS" kind-name="Code rule set" place="folder | Library" file="specs/library/code-rules/python/_index.md:1" item="python" name="Python" status="approved" starred description="What holds for the Python code of every project that names it." fields="Applies to | uspecs3, uspecsui"></win-item-header>
</win-frame>
```

## Parts

- [`Window/Worksets`]: Starred only and the worksets of the hub, which may hold items of any product, the one shown in the accent, with their menu and a new one, [UC-9-1a1], [UC-10-1], [UC-10-1a1], [UC-10-1b1], [UC-10-1c1], [UC-10-1d1]; shows [`Workset`].name
- [`Window/SpecSearch`]: the search of the tree, by names or by contents, of every section of the hub and of the files of the projects: a section with nothing found not shown, what it found at the end of its box, the files counted apart, `0 in 0 items · 5 in 3 files`, what the last search found kept while the next runs, every key typed kept, a bar moving along the bottom edge of its box while a search by contents runs or the files are listed, [UC-5-1], [UC-5-1a1], focused by Contents by Ctrl+Shift+F, [UC-20-1a1]; shows [`Tree`].search
- [`Window/SpecTree`]: the hub whole: its line with its name and Collapse all, which closes every row but the sections and the kinds of the Library; Collapse on a row with an open row under it, shown under the pointer, which closes it and what is under it; Products, a row per product with its collections, Library, its kinds, a design system opening to its components, each with its tile, CMP, then its Origins, Deliverables, and Projects, each a section that folds, with a star on its head that stars it whole; Projects opens to a row per repository, by name, its icon, a book, its name, and the count of its projects, its URL its tooltip, its arrow opening it to its projects and its name its page, one with no project greyed, with no arrow; a project opens to Architecture, its count that of its parts, a click opening its page, then Rules; Architecture opens as a subsystem does, to the files at the root of its Scope, then its parts, its components and subsystems together, by name, each with its tile, CMP or SUB, with no row of Scope, of Components, or of Subsystems, Rules its own topics alone; a component opening to the folders and files of its paths, and a subsystem to its own, then its parts, by name, each folder read when first opened, and a file at the root marked with its component, `· Hub`, when one names it; the `?n` and `!n` of a row open the panel on it alone; what the search, Starred only, or the workset shows, in place, the folders and the files found, each once, under the part that holds it, inside its path, or under the Architecture of their project, before its parts, when no part holds it, Architecture, a subsystem, and a component opening by themselves to what matches, each under the folders over it, and, by contents, the lines of a file found under it, its number first, its match marked, a click opening the file at the line; a pick opens its page, with Ctrl in a new tab, [UC-5-1b1], [UC-4-1], [UC-4-1a1], [UC-4-1d1], [UC-4-1f1], [UC-5-2], [UC-9-1], [UC-9-2], [UC-10-2]; a goal, a use case, and a Scenario have the sign of how far each is implemented before the dot of its status, [UC-4-2]; shows [`Item`].(status, progress)
- [`Window/EditorTabs`]: the preview tab of what was picked
- [`Window/ItemHeader`]: the head of the page of what was picked: its kind, ID, name, status, description, and fields, such as what a rule applies to, the root of a project, its repository, and its URL, or the URL and the default branch of a repository, a URL opening in the browser of the system
- [`Window/FileView`]: the text of a file found, read-only, scrolled to the line picked, its lines numbered from there, [UC-5-1b1]
- [`Window/PageSections`]: the sections of the page of a project, Rules among them
- [`Window/PageSection`]: a section of the page of a project, Rules: the links to the rule sets of the Library, then its own rules; Projects, on the page of a repository: its projects, each a link to its page; or Drawing, on the page of a component of a design system of the Library
- [`Window/ItemBody`]: the body of a page: the tables of the Library, the Violation and the Fix of a rule, or the sections of a project and its architecture
- [`Window/Drawing`]: the drawing of a component of a design system of the Library, in each place that an interaction context of a product that takes it gives it, [UC-4-2]
- [`Window/PanelTabs`]: the format errors and the open questions of the hub whole, each line naming its specification first, `uspecs › `, its filter narrowing it

[USPECSUI]: ../../../../origins/USPECSUI.md
[Maxim]: ../../../../origins/Maxim.md
[UC-4-1]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-2]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-1a1]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-1d1]: ../../../../contexts/browse/uc/UC-4.md
[UC-4-1f1]: ../../../../contexts/browse/uc/UC-4.md
[UC-5-1]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-2]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-1a1]: ../../../../contexts/browse/uc/UC-5.md
[UC-5-1b1]: ../../../../contexts/browse/uc/UC-5.md
[UC-9-1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-2]: ../../../../contexts/worksets/uc/UC-9.md
[UC-9-1a1]: ../../../../contexts/worksets/uc/UC-9.md
[UC-10-1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-2]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1a1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1b1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1c1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-10-1d1]: ../../../../contexts/worksets/uc/UC-10.md
[UC-20-1a1]: ../../../../contexts/browse/uc/UC-20.md
[`Window/Item`]: Item.md
[`Window/Collection`]: Collection.md
[`Window/Model`]: Model.md
[`Window/Product`]: Product.md
[`Window/File`]: File.md
[`Window/DesignSystem`]: DesignSystem.md
[`Workset`]: ../../../../contexts/worksets/model/Workset.md
[`Tree`]: ../../../../contexts/browse/model/Tree.md
[`Item`]: ../../../../contexts/hub/model/Item.md
