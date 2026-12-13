# Tree

The tree of the side bar, where the analyst finds and picks what to read: the hub whole, its line with its name, the folder of its repository, and Collapse all; its sections, from what a product reads to what is technical, Products, Library, Deliverables, and Projects, each a head that folds; under Products a row per product, which opens to its collections, with no switch of a product shown; the Library, always shown, with its design systems, then its rule sets by kind, of products, of projects, and of code, each kind with its `default`, which holds for all, shown empty while it does not exist; a search by names or by contents, Starred only, or a workset of the hub narrows every section, in place, the search finding the folders and the files of the Scope of each project too, and, by contents, their lines that match, each opening its file at the line; a pick opens the page of an item, a group, a product, a deliverable, a project, a rule, or a design system.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-4-1], [UC-4-1a1], [UC-4-1d1], [UC-4-1f1], [UC-5-1], [UC-5-2], [UC-5-1a1], [UC-5-1b1], [UC-9-1], [UC-9-2], [UC-9-1a1], [UC-10-1], [UC-10-2], [UC-10-1a1], [UC-10-1b1], [UC-10-1c1], [UC-10-1d1], [UC-20-1a1]
- leads_to: [`Window/Item`], [`Window/Collection`], [`Window/Product`], [`Window/File`]

## Drawing

### Collapsed

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="Library" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library | preview" active="Library" crumbs="uspecs; Library"></win-editor-tabs>
  <win-item-header kind="folder" kind-name="Library" file="specs/library/_index.md:1" item="" name="Library" description="What the product uspecs and the projects of uspecs share, each taking what it names: the design system of the window of uspecsui, and the rules of their code." fields="Folder | specs/library, as library: of specshub.yml names it"></win-item-header>
  <win-item-body blocks="table | Design system / Profiles / Named by | uspecs / Window / the design of Window of uspecs; table | Rule set / Kind / Rules / Applies to | default / Code rule set / 1 / all projects | python / Code rule set / 3 / {uspecs3}"></win-item-body>
</win-frame>
```

### A rule

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="CR-2" closed="Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | v; 3 | fv | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library; CR | python/CR-2 | preview" active="python/CR-2" crumbs="uspecs; Library; Code rule sets; python; Scripts; CR-2"></win-editor-tabs>
  <win-item-header kind="CR" kind-name="Code rule" place="RS | python" product="Library" file="specs/library/code-rules/python/scripts.md:14" item="python/CR-2" name="All text is UTF-8, explicitly" status="approved" description="Every file opened, the standard streams, every subprocess, and every transport read and write UTF-8, said in the call, as the default encoding of Windows is not UTF-8." fields="When | opening a file, running a subprocess, or printing; Applies to | {uspecs3}"></win-item-header>
  <win-item-body blocks="p | Violation; ul | `open(path)` with no `encoding`, or `subprocess.run(..., text=True)` with no `encoding`; p | Fix; ul | `encoding=&quot;utf-8&quot;` in the call, and the standard streams reconfigured to UTF-8 in `main`"></win-item-body>
</win-frame>
```

### An empty default

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="RS-psr default" closed="Deliverables; Projects" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="folder | Library; RS | product-spec-rules/default | preview" active="product-spec-rules/default" crumbs="uspecs; Library; Product specification rule sets; default"></win-editor-tabs>
  <win-item-header kind="RS" kind-name="Product specification rule set" product="Library" file="specs/library/product-spec-rules/default/, not yet" item="default" name="empty" description="The rules that hold for every product specification of the hub, with nothing named: none yet." fields="Applies to | all products; Rules | none"></win-item-header>
  <win-item-body blocks="p | Its first rule makes it: a file of a topic, `specs/library/product-spec-rules/default/&lt;topic&gt;.md`, titled `# &lt;topic&gt;`, then `## Rules` and `### PSR-1: &lt;statement&gt;` with its status, when, violation, and fix, then the checker, which writes its index. A rule that does not hold for every product goes in a rule set of its own name, which the products it holds for name."></win-item-body>
</win-frame>
```

### A project

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs3" closed="Library" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | v; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs; PRJ | uspecs3 | preview" active="uspecs3" crumbs="uspecs; Projects; uspecs3"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/uspecs3/uspecs3.md:1" item="uspecs3" description="The plugin uspecs3 of Claude Code, with every skill it publishes: for now uspecs-specshub, the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill." fields="Root | ./; Stack | Python, Markdown; Owner | Maxim; Code rule sets | {python}, with {default}, which holds for every project"></win-item-header>
  <win-page-sections sections="Components | 7; Requires | 2; Checks | 4; Rules | 0" emphasis="Rules"></win-page-sections>
  <win-page-section heading="Requires" count="2" collapsed>
    <win-item-body blocks="ul | uv, `uv`: runs `uspecs.py` and the tests, the version of Python in the header of each script | Pyright: run by `uspecs.py skill` through `uvx`"></win-item-body>
  </win-page-section>
  <win-page-section heading="Checks" count="4" collapsed>
    <win-item-body blocks="ul | `uspecs.py skill`: the rules of the skill against its checks, the links of its files, and Pyright on its scripts | `uspecs.py` on the example: a workspace that every change of the skill is checked on | `uspecs.py .`: the specifications of this workspace, against the skill as it is now | `test_reserve.py`: `uspecs.py reserve` against bare remotes of its own"></win-item-body>
  </win-page-section>
  <win-page-section heading="Components" count="7" collapsed>
    <win-item-body blocks="ul | MetaModel: the types of SpecsHub | Format: how a specification is written in files | Procedures: what the agent does | Checker: `uspecs.py` and its modules | Example: a workspace that every change is checked on | Plugin: the manifest of the plugin and of the marketplace | Tests: `uspecs.py reserve` against bare remotes"></win-item-body>
  </win-page-section>
  <win-page-section heading="Rules" count="0">
    <win-item-body blocks="p | From the Library, each opening its rule set there:; ul | {code-rules/default}: 1 rule, holds for every project | {code-rules/python}: 3 rules, named by the project; p | Its own: none. A rule of its own goes in `specs/projects/uspecs3/code-rules/&lt;topic&gt;.md`."></win-item-body>
  </win-page-section>
</win-frame>
```

### A project opened

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs3" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | v; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | pv | Scope | ./ | 3; 3 | dv | .claude/ | |; 4 | dv | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | dv | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | pv | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecs3 | preview" active="uspecs3" crumbs="uspecs; Projects; uspecs3; Scope"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/uspecs3/uspecs3.md:10" item="uspecs3" description="The plugin uspecs3 of Claude Code, with every skill it publishes: for now uspecs-specshub, the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill." fields="Root | ./; Stack | Python, Markdown; Owner | Maxim; Code rule sets | {python}, with {default}, which holds for every project"></win-item-header>
  <win-page-sections sections="Architecture | 7; Scope | 3; Rules | 0" emphasis="Scope"></win-page-sections>
  <win-page-section heading="Architecture" count="7" collapsed>
    <win-item-body blocks="p | The project as its root Subsystem: its components, its subsystems, and its flows."></win-item-body>
  </win-page-section>
  <win-page-section heading="Scope" count="3">
    <win-item-body blocks="p | The files of the project: under its root, `./`, those its patterns take, as a `.gitignore` reads them, and none that Git ignores.; ul | `/.claude/` | `/.claude-plugin/` | `/projects/uspecs/`"></win-item-body>
  </win-page-section>
  <win-page-section heading="Rules" count="0" collapsed>
    <win-item-body blocks="p | No rules of its own; it takes `code-rules/default` and `code-rules/python` from the Library."></win-item-body>
  </win-page-section>
</win-frame>
```

### Own rules

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="CR uspecsui/CR-1" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | v; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | pv | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | fv | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; CR | uspecsui/CR-1 | preview" active="uspecsui/CR-1" crumbs="uspecs; Projects; uspecsui; Rules; Threads; CR-1"></win-editor-tabs>
  <win-item-header kind="CR" kind-name="Code rule" place="PRJ | uspecsui" file="specs/projects/uspecsui/code-rules/threads.md:5" item="uspecsui/CR-1" name="The UI thread reads no file" status="draft" description="Made up for this drawing, uspecsui has no rules of its own: a rule of the code rule set of the project alone, in its folder code-rules, which no other project takes." fields="When | reading a specification or a setting from the window; Applies to | {uspecsui}"></win-item-header>
  <win-item-body blocks="p | Violation; ul | `std::fs::read` called in a handler of the window; p | Fix; ul | the read moved to the hub, off the UI thread, its result sent back"></win-item-body>
</win-frame>
```

### Architecture opened

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="part uspecsui Architecture" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | v; 2 | pv | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; PRJ | uspecsui: Architecture | preview" active="uspecsui: Architecture" crumbs="uspecs; Projects; uspecsui; Architecture"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Architecture" file="specs/projects/uspecsui/uspecsui.md:26" item="uspecsui" name="Architecture" description="The project as its root subsystem, the C3 view of C4 for whoever develops it: its components, its subsystems, and the flows between them, and the projects and systems it uses."></win-item-header>
  <win-page-sections sections="Components | 6; Subsystems | 0; Flows | 6; Uses | 3" emphasis="Components"></win-page-sections>
  <win-page-section heading="Components" count="6">
    <win-item-body blocks="ul | Model, `crates/uspecs-model/`: reads a specification into its model, its items and their links, checked against `uspecs.py` by `tests/parity.rs` | App, `src/app/`: the window, its tree, tabs, pages, panel, menus, and worksets | Hub, `src/hub.rs`, `src/watch.rs`: the products of a folder, read off the UI thread, and read again when their files change | State, `src/state.rs`, `src/settings.rs`: what the app keeps between runs, and what the person chooses | Launcher, `npm/`, `scripts/`: the npm package, its launcher, and the staging of its app | Installer, `install/`: installs the alpha on Windows and on macOS"></win-item-body>
  </win-page-section>
  <win-page-section heading="Subsystems" count="0" collapsed>
    <win-item-body blocks="p | None: a subsystem is a line of its parent until it has subsystems or flows of its own, then a file, `subsystems/&lt;ID&gt;.md`, and a row under Architecture in the tree."></win-item-body>
  </win-page-section>
  <win-page-section heading="Flows" count="6">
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

### Problems of the hub

```html
<win-frame product="uspecs" questions="2" problems="2" panel="Problems" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 2 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs" closed="Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | > | 2/1; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | > | 0/1; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs | preview" active="uspecs" crumbs="uspecs"></win-editor-tabs>
  <win-item-header kind="PRD" kind-name="Product" file="specs/products/uspecs/_index.md:1" item="uspecs" description="The two problems are made up for these drawings, the hub has none; the open questions are those of G-4 and R-6."></win-item-header>
  <win-panel tab="Problems" data-problems="uspecs › contexts/browse/uc/UC-4.md:41 | ActionStep-BR-11 | the outcome Tab is not linked in the sentence of the step; uspecs3 › uspecs3.md:36 | Subsystem-BR-3 | the component Tests says only what its name and its folder say" data-questions="uspecs › G-4 | Maxim | Which of the chat, the terminal, and voice input comes first?; uspecs › R-6 | Maxim | Does the speech become text on the machine, in the cloud, or both?"></win-panel>
</win-frame>
```

### Problems of a product

```html
<win-frame product="uspecs" questions="2" problems="2" panel="Problems" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 2 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="uspecs" closed="Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | > | 2/1; 2 | > | Goals and non-goals | |; 2 | > | Actors | |; 2 | > | Rules and requirements | |; 2 | > | Contexts | |; 2 | > | Knowledge | |; 2 | > | Verification | |; 2 | > | Design | |; 0 | section | Library | | 3; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 1 | s | Product specification rule sets | | 0; 2 | RS-psr | default | empty · all products |; 1 | s | Project specification rule sets | | 0; 2 | RS-pjsr | default | empty · all projects |; 1 | s | Code rule sets | | 2; 2 | RS | default | | 1 | >; 3 | f> | Names | | 1; 4 | CR | CR-1 | The repository names no one who uses uspecs | approved; 2 | RS | python | | 3 | >; 3 | f> | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | f> | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | > | 0/1; 2 | p> | Architecture | | 7; 3 | v | Components | | 7; 4 | CMP | MetaModel | the types of SpecsHub |; 4 | CMP | Format | how a specification is written |; 4 | CMP | Procedures | what the agent does |; 4 | CMP | Checker | uspecs.py and its modules |; 4 | CMP | Example | checked on every change |; 4 | CMP | Plugin | the manifests |; 4 | CMP | Tests | uspecs.py reserve |; 2 | p> | Scope | ./ | 3; 3 | d> | .claude/ | |; 4 | d> | .claude-plugin/ | |; 4 | d> | skills/ | |; 3 | d> | .claude-plugin/ | |; 4 | file | marketplace.json | |; 3 | d> | projects/uspecs/ | |; 4 | d> | tests/ | |; 2 | p> | Rules | | 0; 3 | ln | code-rules/default | | RS default; 3 | ln | code-rules/python | | RS python; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs | preview" active="uspecs" crumbs="uspecs"></win-editor-tabs>
  <win-item-header kind="PRD" kind-name="Product" file="specs/products/uspecs/_index.md:1" item="uspecs" description="The two problems are made up for these drawings, the hub has none; the open questions are those of G-4 and R-6."></win-item-header>
  <win-panel tab="Problems" data-filter-problems="uspecs › " data-problems="uspecs › contexts/browse/uc/UC-4.md:41 | ActionStep-BR-11 | the outcome Tab is not linked in the sentence of the step; uspecs3 › uspecs3.md:36 | Subsystem-BR-3 | the component Tests says only what its name and its folder say" data-questions="uspecs › G-4 | Maxim | Which of the chat, the terminal, and voice input comes first?; uspecs › R-6 | Maxim | Does the speech become text on the machine, in the cloud, or both?"></win-panel>
</win-frame>
```

### A workset of the hub

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" active="Viewer" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="UC-10" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 2 | v; 2 | v | Contexts | | 2; 3 | v | worksets | | 2; 4 | v | Use cases | | 2; 5 | UC | UC-9 | Star an item | approved; 5 | UC | UC-10 | Manage the worksets | approved; 0 | section | Library | | 1; 1 | s | Design systems | | 1; 2 | DS | uspecs | foundations and tokens | approved; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 1; 1 | PRJ | uspecsui | | | >; 2 | p> | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification |; 4 | CMP | App | the window |; 4 | CMP | Hub | the products of a folder |; 4 | CMP | State | kept between runs |; 4 | CMP | Launcher | the npm package |; 4 | CMP | Installer | Windows and macOS |; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | |; 3 | d> | npm/ | |; 3 | d> | scripts/ | |; 3 | d> | src/ | |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1; 3 | ln | code-rules/default | | RS default; 3 | f> | Threads | | 1; 4 | CR | uspecsui/CR-1 | The UI thread reads no file | draft"></win-spec-tree>
  <win-editor-tabs tabs="PRD | uspecs; UC | UC-10 | preview" active="UC-10" crumbs="uspecs; Contexts; worksets; Use cases; UC-10"></win-editor-tabs>
  <win-item-header kind="UC" kind-name="Use case" place="CTX | worksets" product="uspecs" file="specs/products/uspecs/contexts/worksets/uc/UC-10.md:1" item="UC-10" name="Manage the worksets" status="approved" description="The analyst shows, makes, changes, and deletes the worksets of the hub, each of any product, deliverable, project, or the Library; today of a specification."></win-item-header>
</win-frame>
```

### Searched by names

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search mode="Names" text="uspecs3"></win-spec-search>
  <win-spec-tree hub="uspecs" match="uspecs3" selected="uspecs3" rows="0 | section | Projects | | 2; 1 | PRJ | uspecs3 | |; 1 | PRJ | uspecs3-devops | |"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecs3 | preview" active="uspecs3" crumbs="uspecs; Projects; uspecs3"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" file="specs/projects/uspecs3/uspecs3.md:1" item="uspecs3" description="The plugin uspecs3 of Claude Code, with every skill it publishes: for now uspecs-specshub, the MetaModel of SpecsHub, its format and rules, the procedures of the agent, and the checker; with the tests of the skill." fields="Root | ./; Stack | Python, Markdown; Owner | Maxim; Code rule sets | {python}, with {default}, which holds for every project"></win-item-header>
</win-frame>
```

### Searched files

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search mode="Contents" text="file_line" count="0 in 0 items · 5 in 3 files"></win-spec-search>
  <win-spec-tree hub="uspecs" match="file_line" selected="hubtree.rs" rows="0 | section | Projects | | 4; 1 | PRJ | uspecsui | | | v; 2 | pv | Scope | projects/rust/uspecsui/ | 3; 3 | dv | src/ | |; 4 | dv | app/ | |; 5 | file | files.rs | |; 6 | hit | 328 | let wanted = state.file_line.read().clone(); 6 | hit | 331 | let mut at = state.file_line; 5 | file | hubtree.rs | |; 6 | hit | 787 | let mut at = state.file_line; 5 | file | mod.rs | |; 6 | hit | 248 | file_line: Signal&lt;Option&lt;(String, usize, String)&gt;&gt;,; 6 | hit | 850 | file_line,"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; file | uspecsui: src/app/hubtree.rs | preview" active="uspecsui: src/app/hubtree.rs" crumbs="uspecs; Projects; uspecsui; Scope; src/; app/; hubtree.rs"></win-editor-tabs>
  <win-item-header kind="file" kind-name="File" place="PRJ | uspecsui" file="projects/rust/uspecsui/src/app/hubtree.rs" item="src/app/hubtree.rs" fields="Component | App; Size | 33 KB"></win-item-header>
  <win-file-view first="785" text="            onclick: move |event| {\n                let mut at = state.file_line;\n                at.set(Some((page.clone(), number, text.clone())));\n                state.click(&amp;event, Page::Hub(page.clone()));\n            },"></win-file-view>
</win-frame>
```

### Searching by contents

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search mode="Contents" text="file_lines" count="0 in 0 items · 5 in 3 files" busy></win-spec-search>
  <win-spec-tree hub="uspecs" match="file_line" selected="hubtree.rs" rows="0 | section | Projects | | 4; 1 | PRJ | uspecsui | | | v; 2 | pv | Scope | projects/rust/uspecsui/ | 3; 3 | dv | src/ | |; 4 | dv | app/ | |; 5 | file | files.rs | |; 6 | hit | 328 | let wanted = state.file_line.read().clone(); 6 | hit | 331 | let mut at = state.file_line; 5 | file | hubtree.rs | |; 6 | hit | 787 | let mut at = state.file_line; 5 | file | mod.rs | |; 6 | hit | 248 | file_line: Signal&lt;Option&lt;(String, usize, String)&gt;&gt;,; 6 | hit | 850 | file_line,"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; file | uspecsui: src/app/hubtree.rs | preview" active="uspecsui: src/app/hubtree.rs" crumbs="uspecs; Projects; uspecsui; Scope; src/; app/; hubtree.rs"></win-editor-tabs>
  <win-item-header kind="file" kind-name="File" place="PRJ | uspecsui" file="projects/rust/uspecsui/src/app/hubtree.rs" item="src/app/hubtree.rs" fields="Component | App; Size | 33 KB"></win-item-header>
</win-frame>
```

### Components opened

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="Hub" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | v; 2 | pv | Architecture | | 6; 3 | v | Components | | 6; 4 | CMP | Model | reads a specification | | >; 4 | CMP | App | the window | | >; 4 | CMP | Hub | the products of a folder | | v; 5 | file | src/hub.rs | |; 5 | file | src/watch.rs | |; 5 | file | src/workspace.rs | |; 4 | CMP | State | kept between runs | | >; 4 | CMP | Launcher | the npm package | | >; 4 | CMP | Installer | Windows and macOS | | >; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 2 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; CMP | uspecsui: Hub | preview" active="uspecsui: Hub" crumbs="uspecs; Projects; uspecsui; Architecture; Hub"></win-editor-tabs>
  <win-item-header kind="CMP" kind-name="Component" place="PRJ | uspecsui" file="specs/projects/uspecsui/uspecsui.md:32" item="Hub" description="The products of a folder, or of the workspace it is in, with its Library, its deliverables, and its projects, read off the UI thread, and read again when their files change." fields="Project | uspecsui; Subsystem | the root; Paths | `src/hub.rs`, `src/watch.rs`, `src/workspace.rs`"></win-item-header>
</win-frame>
```

### Scope opened

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="part uspecsui Scope" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | v; 2 | p> | Architecture | | 6; 2 | pv | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | Installer |; 3 | d> | npm/ | Launcher |; 3 | d> | scripts/ | Launcher |; 3 | dv | src/ | |; 4 | d> | app/ | App |; 4 | file | anatomy.rs | |; 4 | file | hub.rs | Hub |; 4 | file | icons.rs | |; 4 | file | log.rs | |; 4 | file | main.rs | |; 4 | file | remote.rs | |; 4 | file | settings.rs | State |; 4 | file | state.rs | State |; 4 | file | watch.rs | Hub |; 4 | file | workspace.rs | Hub |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; PRJ | uspecsui: Scope | preview" active="uspecsui: Scope" crumbs="uspecs; Projects; uspecsui; Scope"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" place="PRJ | uspecsui" file="specs/projects/uspecsui/uspecsui.md:1" item="Scope" description="Under its root, projects/rust/uspecsui/, what its patterns take, as a .gitignore reads them; the tree shows its folders and files." fields="Root | projects/rust/uspecsui/, no patterns, the root whole"></win-item-header>
</win-frame>
```

### Collapse on a row

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" hover="uspecsui" selected="part uspecsui Scope" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | v; 2 | p> | Architecture | | 6; 2 | pv | Scope | projects/rust/uspecsui/ | 9; 3 | d> | crates/ | |; 3 | d> | icons/ | |; 3 | d> | install/ | Installer |; 3 | d> | npm/ | Launcher |; 3 | d> | scripts/ | Launcher |; 3 | dv | src/ | |; 4 | d> | app/ | App |; 4 | file | anatomy.rs | |; 4 | file | hub.rs | Hub |; 4 | file | icons.rs | |; 4 | file | log.rs | |; 4 | file | main.rs | |; 4 | file | remote.rs | |; 4 | file | settings.rs | State |; 4 | file | state.rs | State |; 4 | file | watch.rs | Hub |; 4 | file | workspace.rs | Hub |; 3 | file | Cargo.toml | |; 3 | file | Dioxus.toml | |; 3 | file | README.md | |; 2 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; PRJ | uspecsui: Scope | preview" active="uspecsui: Scope" crumbs="uspecs; Projects; uspecsui; Scope"></win-editor-tabs>
  <win-item-header kind="PRJ" kind-name="Project" place="PRJ | uspecsui" file="specs/projects/uspecsui/uspecsui.md:1" item="Scope" description="Under its root, projects/rust/uspecsui/, what its patterns take, as a .gitignore reads them; the tree shows its folders and files." fields="Root | projects/rust/uspecsui/, no patterns, the root whole"></win-item-header>
</win-frame>
```

### Starred only in the hub

```html
<win-frame product="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 TODO">
  <win-worksets sets="Viewer; Checker" count="2" starred></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="python" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 1 | v; 2 | v | Contexts | | 1; 3 | v | worksets | | 1; 4 | v | Use cases | | 1; 5 | UC | UC-9 | Star an item | approved; 0 | section | Library | | 1; 1 | s | Code rule sets | | 1; 2 | RS | python | | 3 | v; 3 | fv | Scripts | | 2; 4 | CR | CR-1 | A script with a main declares its metadata | approved; 4 | CR | CR-2 | All text is UTF-8, explicitly | approved; 3 | fv | Types | | 1; 4 | CR | CR-3 | An untyped value is annotated where it enters typed code | approved; 0 | section | Projects | | 4 | *; 1 | PRJ | uspecs2-devops | |; 1 | PRJ | uspecs3 | | | >; 1 | PRJ | uspecs3-devops | |; 1 | PRJ | uspecsui | | | v; 2 | p> | Architecture | | 6; 2 | p> | Scope | projects/rust/uspecsui/ | 9; 2 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="RS | code-rules/python | preview" active="code-rules/python" crumbs="uspecs; Library; Code rule sets; python"></win-editor-tabs>
  <win-item-header kind="RS" kind-name="Code rule set" place="folder | Library" file="specs/library/code-rules/python/_index.md:1" item="python" name="Python" status="approved" starred description="What holds for the Python code of every project that names it." fields="Applies to | uspecs3, uspecsui"></win-item-header>
</win-frame>
```

## Parts

- [`Window/Worksets`]: Starred only and the worksets of the hub, which may hold items of any product, the one shown in the accent, with their menu and a new one, [UC-9-1a1], [UC-10-1], [UC-10-1a1], [UC-10-1b1], [UC-10-1c1], [UC-10-1d1]; shows [`Workset`].name
- [`Window/SpecSearch`]: the search of the tree, by names or by contents, of every section of the hub and of the files of the projects: a section with nothing found not shown, what it found at the end of its box, the files counted apart, `0 in 0 items · 5 in 3 files`, what the last search found kept while the next runs, every key typed kept, a bar moving along the bottom edge of its box while a search by contents runs or the files are listed, [UC-5-1], [UC-5-1a1], focused by Contents by Ctrl+Shift+F, [UC-20-1a1]; shows [`Tree`].search
- [`Window/SpecTree`]: the hub whole: its line with its name and Collapse all, which closes every row but the sections and the kinds of the Library; Collapse on a row with an open row under it, shown under the pointer, which closes it and what is under it; Products, a row per product with its collections, Library, Deliverables, and Projects, each a section that folds, with a star on its head that stars it whole; a project opens to Architecture, its Components and Subsystems, then Scope, and Rules, a link of Rules opening its rule set in the Library; a component opening to the folders and files of its paths, and Scope to those of the project, each folder read when first opened and each entry marked with its component, `· Hub`; the `?n` and `!n` of a row open the panel on it alone; what the search, Starred only, or the workset shows, in place, the folders and the files found under the Scope of their project, each under the folders over it, and, by contents, the lines of a file found under it, its number first, its match marked, a click opening the file at the line; a pick opens its page, with Ctrl in a new tab, [UC-5-1b1], [UC-4-1], [UC-4-1a1], [UC-4-1d1], [UC-4-1f1], [UC-5-2], [UC-9-1], [UC-9-2], [UC-10-2]; shows [`Item`].status
- [`Window/EditorTabs`]: the preview tab of what was picked
- [`Window/ItemHeader`]: the head of the page of what was picked: its kind, ID, name, status, description, and fields, such as what a rule applies to or the root of a project
- [`Window/FileView`]: the text of a file found, read-only, scrolled to the line picked, its lines numbered from there, [UC-5-1b1]
- [`Window/PageSections`]: the sections of the page of a project, Rules among them
- [`Window/PageSection`]: a section of the page of a project; Rules: the links to the rule sets of the Library, then its own rules
- [`Window/ItemBody`]: the body of a page: the tables of the Library, the Violation and the Fix of a rule, or the sections of a project and its architecture
- [`Window/PanelTabs`]: the problems and the open questions of the hub whole, each line naming its specification first, `uspecs › `, its filter narrowing it

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-4-1]: ../../../../contexts/browse/uc/UC-4.md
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
[`Window/Product`]: Product.md
[`Window/File`]: File.md
[`Workset`]: ../../../../contexts/worksets/model/Workset.md
[`Tree`]: ../../../../contexts/browse/model/Tree.md
[`Item`]: ../../../../contexts/hub/model/Item.md
