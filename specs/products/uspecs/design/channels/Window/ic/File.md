# File

The page of a file of a project in a tab of the editor, where the analyst reads the code that a component is: its path, the project and the component it is of, and its size; then its text, read-only, in mono, as written, each line numbered; a file over 1 MB with a warning over it that it is too large, and its first megabyte alone, and a file that is not text with a warning and nothing of it. A right click opens it on the remote or in the editor of the system.

- upstreams: [Maxim]
- status: approved
- supports: [UC-4-1f1]
- leads_to: [`Window/Tree`]

## Drawing

### A file

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="src/watch.rs" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecsui | | | v; 3 | pv | Architecture | | 6; 4 | file | Cargo.toml | |; 4 | file | Dioxus.toml | |; 4 | file | README.md | |; 4 | CMP | App | the window | | >; 4 | CMP | Hub | the products of a folder | | v; 5 | file | src/hub.rs | |; 5 | file | src/watch.rs | |; 5 | file | src/workspace.rs | |; 4 | CMP | Model | reads a specification | | >; 4 | CMP | State | kept between runs | | >; 3 | p> | Rules | | 1"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecsui; file | uspecsui: src/watch.rs | preview" active="uspecsui: src/watch.rs" crumbs="uspecs; Projects; uspecs; uspecsui; Architecture; Hub; watch.rs"></win-editor-tabs>
  <win-item-header kind="file" kind-name="File" place="PRJ | uspecsui" file="projects/rust/uspecsui/src/watch.rs" item="src/watch.rs" fields="Component | Hub; Size | 6 KB"></win-item-header>
  <win-file-view text="//! Watches the folders of the hub, and reads them again when their files change.\n\nuse std::path::Path;\n\n/// Whether an event of the file system concerns the hub: a file of a folder of its configuration, or the configuration itself.\nfn is_relevant(root: &amp;Path, path: &amp;Path) -&gt; bool {\n    path.starts_with(root)\n}"></win-file-view>
</win-frame>
```

### A file too large

```html
<win-frame hub="uspecs" questions="2" problems="0" stats="1 product · 284 items · 1 deliverable · 4 projects · 4 rules · 0 problems · 2 open questions">
  <win-worksets sets="Viewer; Checker" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree hub="uspecs" selected="menu.json" closed="Products; Library; Deliverables" rows="0 | section | Products | | 1; 1 | PRD | uspecs | | 284 | >; 0 | section | Library | | 3; 0 | section | Deliverables | | 1; 1 | DLV | uspecsui | desktop app | approved; 0 | section | Projects | | 4; 1 | rv | uspecs | | 4; 2 | PRJ | uspecs3 | | | v; 3 | pv | Architecture | | 7; 4 | CMP | Example | checked on every change | | v; 5 | dv | fixtures/ | |; 6 | file | menu.json | |; 3 | p> | Rules | | 0"></win-spec-tree>
  <win-editor-tabs tabs="PRJ | uspecs3; file | uspecs3: fixtures/menu.json | preview" active="uspecs3: fixtures/menu.json" crumbs="uspecs; Projects; uspecs; uspecs3; Architecture; Example; fixtures/; menu.json"></win-editor-tabs>
  <win-item-header kind="file" kind-name="File" place="PRJ | uspecs3" file="fixtures/menu.json" item="fixtures/menu.json" fields="Component | Example; Size | 3.2 MB"></win-item-header>
  <win-file-view warning="The file is too large: 3.2 MB, its first megabyte alone shown. Open it in the editor to read it whole." text="{\n  &quot;menu&quot;: [\n    { &quot;id&quot;: 1, &quot;name&quot;: &quot;Espresso&quot;, &quot;price&quot;: 2.4 },\n    { &quot;id&quot;: 2, &quot;name&quot;: &quot;Cappuccino&quot;, &quot;price&quot;: 3.1 },"></win-file-view>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open down to the file, under its component, or under Architecture for a file at the root of its Scope, its row selected, [UC-4-1f1]
- [`Window/EditorTabs`]: the preview tab of the file, and its breadcrumbs, by its components: the hub, the repository, the project, Architecture, each subsystem over its component, its component, the path of the component and its folders down to it, and the file, [UC-4-1f1]
- [`Window/ItemHeader`]: the head of the file: its path, its project, its component, and its size, [UC-4-1f1]
- [`Window/FileView`]: the text of the file, read-only, its lines numbered, or the warning that it is too large, over its first megabyte, or that it is not text, [UC-4-1f1]

[Maxim]: ../../../../origins/Maxim.md
[UC-4-1f1]: ../../../../contexts/browse/uc/UC-4.md
[`Window/Tree`]: Tree.md
