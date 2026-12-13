# uspecsui

A viewer of [uspecs](https://github.com/untillpro/uspecs) specifications, for the people who design systems. It reads the model of a SpecsHub specification, not its files: the items by context and by type, and the page of each item, with what it links and what links it.

Windows only for now.

## Run

```text
npx uspecsui path/to/spec
npx uspecsui path/to/hub                   every product of a specifications hub, a folder of products, or with products/ or specs/products/
npx uspecsui --open shop:UC-3 path/to/hub   open the page of an item, by its product and its ID, or by its hub too, e.g. shop/shop:UC-3
npx uspecsui --list path/to/spec           print the items by kind, and the problems, with no window
```

Or install it:

```text
npm install -g uspecsui
uspecsui path/to/spec
```

## What it shows

- Every product of a specifications hub, one at a time, switched in the heading Products of the tree, each followed as it comes and goes
- The model browser: the items of the root by folder, then each context with its model, its use cases, and its Scenarios; each with its status, its problems, and its `// TODO` marks
- The search, in the same tree, over the hub: by names, the ID or the name of an item, a rule, a project, or a folder or a file of a project, or by contents, the text of an item or of a file of a project, with the lines that match under it, a line of a file opening it at the line; the files searched on several threads with the crates of ripgrep, what the Scope of the project takes and Git does not ignore
- Find in the page, Ctrl+F: every match on the page of the active tab marked, Enter and Shift+Enter going through them, a folded section unfolded to its match; Ctrl+Shift+F the search of the tree by contents
- The page of an item: its fields, with every link clickable; for an Entity, its states with the use cases that set them and those that need them; for a use case, its paths and steps; what it links, the upstreams marked, and what links it
- The page of a product: the items by kind, every problem, and every open question, with the version of the format it is written in
- SpecsHub 0.15; a specification of a newer version opens with a notice that uspecsui is behind
- The design of a product: its design systems and its channels in the tree, and the drawing of each interaction context, drawn live by its design systems, in each theme and layout of its shell, with its parts; each component drawn alone, in each place that a drawing gives it; its anatomy and the navigation map of a channel, as the checker writes them, each in a window of its own, from the pages of its interaction contexts and of its shell
- Tabs, as a code editor has them: a click opens an item in the preview tab, which the next click reuses, and Ctrl+click in a new tab; Back and Forward go through one history for the window
- The panel: the open questions and the problems of the product shown, of what the tree shows of it
- The window follows the files: a change is read again within 50 ms, only the files that changed
- Stars and worksets: star the items you work on, and make a workset of them with `+`, a named list that a click shows in the tree; Starred only shows what is starred, with the groups that hold it
- Two looks, Warm and Code editor, each light or dark, chosen under Themes in the menu of the gear at the bottom left, as in VS Code, which also checks for updates
- The tree and the panel resize by dragging the gaps between them, and a double click gives their sizes back
- The terminal is free once the window opens; a log, a file a day in `~/.local/state/uspecsui/logs`, shown in Output, a tab of the panel, with Copy for a report
- The window opens as it was closed: its position and its size, the width of the tree and the height of the panel, and, for each specification, the tabs, the tree, and the panel; kept in `~/.local/state/uspecsui/state.json`

What it does in full, with its use cases and its rules, is in its [specification](https://github.com/untillpro/uspecs/tree/main/specs/products/uspecs).

It needs Node.js, and WebView2, which Windows 11 has.

Source: <https://github.com/untillpro/uspecs/tree/main/projects/rust/uspecsui>
