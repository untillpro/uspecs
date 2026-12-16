//! The root of the window, `App`: the state it starts from, what the last run left, and its parts, laid out.

use super::*;

/// The lists of the files of the projects, each a number of its own, so that one that ends after a later one is dropped.
static LISTS: AtomicU64 = AtomicU64::new(0);

/// Lists the folders and the files of the Scope of every project again, off the UI thread, in the scope of the window, which owns the
/// signals it sets.
fn reindex(hub: Signal<Option<Arc<Hub>>>, mut file_index: Signal<Option<Arc<search::FileIndex>>>) {
    let Some(workspace) = hub.peek().as_ref().and_then(|hub| hub.workspace.clone()) else {
        file_index.set(None);
        return;
    };
    let list = LISTS.fetch_add(1, Ordering::Relaxed) + 1;
    spawn(async move {
        let Ok(index) = tokio::task::spawn_blocking(move || search::index(&workspace)).await else { return };
        if LISTS.load(Ordering::Relaxed) == list && file_index.peek().as_deref() != Some(&index) {
            file_index.set(Some(Arc::new(index)));
        }
    });
}

/// A key of a folder of a project, `project/<p>/dir/<path>`, which has no page: the Scope of its project, the page shown, and the key
/// itself, whose rows of the tree, down to the component whose path holds the folder, open when the specifications hub is read.
fn folder_scope(key: &str) -> Option<(String, String)> {
    let rest = key.strip_prefix("project/")?;
    let (project, _) = rest.split_once("/dir/")?;
    Some((format!("project/{project}/scope"), key.to_string()))
}

#[component]
pub fn App() -> Element {
    // What the last run left for this specification; --open wins over its page, which then opens at its top
    let saved = use_hook(saved_status);
    let opened = crate::OPEN.get().cloned();
    let hub = use_signal(|| None::<Arc<Hub>>);
    let first = first_product();
    // The tabs the last run left, or its page in the preview tab, as a build before the tabs left it; --open opens its page in the
    // tab that has it, or in the active tab, at its top
    let (start_tabs, start_active, start_open) = use_hook(|| {
        let mut tabs = saved.tabs.clone();
        if tabs.is_empty() {
            tabs.push(state::EditorTab { page: saved.page.clone(), scroll: saved.scroll, preview: true, pinned: false, used: 0 });
        }
        let mut active = saved.active_tab.min(tabs.len() - 1);
        // A folder has no page: a tab of one, left by an older build, shows the Scope of its project, once
        let was = tabs[active].page.clone();
        for tab in tabs.iter_mut() {
            if let Page::Hub(key) = &tab.page
                && let Some((scope, _)) = folder_scope(key)
            {
                tab.page = Page::Hub(scope);
            }
        }
        let shown_page = match &was {
            Page::Hub(key) => folder_scope(key).map_or(was.clone(), |(scope, _)| Page::Hub(scope)),
            other => other.clone(),
        };
        let mut seen: Vec<Page> = Vec::new();
        tabs.retain(|tab| {
            let first = !seen.contains(&tab.page);
            seen.push(tab.page.clone());
            first
        });
        active = tabs.iter().position(|tab| tab.page == shown_page).unwrap_or(0);
        let mut start_open: Option<String> = None;
        // The tabs pinned first, in their order, as a state written by hand may not have them; the active tab where it went
        let shown = tabs[active].page.clone();
        tabs.sort_by_key(|tab| !tab.pinned);
        active = tabs.iter().position(|tab| tab.page == shown).unwrap_or(0);
        if let Some(key) = &opened {
            // A page of the specifications hub by its place, e.g. `library/code-rules/python#CR-2` or `project/uspecsui`; else an item of a product
            let hub_page = ["library", "deliverable/", "project/"].iter().any(|start| key.starts_with(start));
            // A folder, which has no page, the Scope of its project, the folder open in the tree
            let page = match folder_scope(key) {
                Some((scope, folder)) => {
                    start_open = Some(folder);
                    Page::Hub(scope)
                }
                None if hub_page => Page::Hub(key.clone()),
                None => Page::Item(hub::qualify(key, &first)),
            };
            match tabs.iter().position(|tab| tab.page == page) {
                Some(at) => active = at,
                None => tabs[active].page = page,
            }
            tabs[active].scroll = 0.0;
        }
        for tab in tabs.iter_mut() {
            tab.used = next_use();
        }
        tabs[active].used = next_use();
        (tabs, active, start_open)
    });
    let page = use_signal(|| start_tabs[start_active].page.clone());
    let tabs = use_signal(|| start_tabs.clone());
    let active = use_signal(|| start_active);
    let back = use_signal(Vec::<Entry>::new);
    let forward = use_signal(Vec::<Entry>::new);
    let left = use_signal(|| saved.left.clone());
    let filter = use_signal(|| saved.filter.clone());
    let search_by = use_signal(|| saved.search.by);
    let contents = use_signal(|| saved.search.contents.clone());
    let found = use_signal(|| Arc::new(HashMap::<String, HashMap<usize, Found>>::new()));
    let found_for = use_signal(String::new);
    let folded = use_signal(HashSet::<String>::new);
    let expanded = use_signal(|| saved.expanded.iter().cloned().collect::<HashSet<String>>());
    // A folder of --open, its rows opened once the specifications hub is read, as the components over it are known only then
    let mut open_folder = use_signal(|| start_open.clone());
    let panel = use_signal(|| saved.panel.tab);
    let todo_who = use_signal(|| saved.panel.who.clone());
    let todo_text = use_signal(|| saved.panel.todo_text.clone());
    let problem_text = use_signal(|| saved.panel.problem_text.clone());
    let todo_focus = use_signal(|| None::<(String, usize)>);
    let glossary_at = use_signal(|| None::<String>);
    let er_filters = use_signal(HashMap::<String, String>::new);
    let sections = use_signal(BTreeSet::<String>::new);
    // The stars of 0.3.0 stay, Starred; the worksets of the build whose worksets had stars of their own keep them as their items, and
    // the stars of its default set go back to Starred
    let (sets, before) = saved.worksets.clone().current();
    let before = before.unwrap_or_default();
    let worksets = use_signal(|| sets.clone());
    let stars = use_signal(|| saved.stars.iter().chain(&before.items).cloned().collect::<BTreeSet<String>>());
    let star_groups = use_signal(|| saved.star_groups.iter().chain(&before.groups).cloned().collect::<BTreeSet<String>>());
    let starred_only = use_signal(|| saved.starred_only);
    let settings = use_signal(|| crate::SETTINGS.get().copied().unwrap_or_default());
    let layout = use_signal(|| crate::SAVED.get().map(|saved| saved.layout).unwrap_or_default());
    let sash = use_signal(|| None::<SashDrag>);
    let notice = use_signal(|| None::<Notice>);
    let files = use_signal(HashMap::<PathBuf, Loaded>::new);
    let loading = use_signal(HashSet::<PathBuf>::new);
    let file_index = use_signal(|| None::<Arc<search::FileIndex>>);
    let file_changes = use_signal(|| 0u64);
    let by_name = use_memo(move || {
        let text = filter.read().to_lowercase();
        match (*file_index.read()).clone() {
            Some(index) if *search_by.read() == SearchBy::Names && !text.is_empty() => Arc::new(search::by_name(&index, &text)),
            _ => Arc::new(search::FileFound::default()),
        }
    });
    let by_text = use_signal(|| Arc::new(search::FileFound::default()));
    let listing = use_memo(move || file_index.read().is_none() && hub.read().as_ref().is_some_and(|hub| hub.workspace.is_some()));
    let file_line = use_signal(|| None::<(String, usize, String)>);
    let state = use_context_provider(|| State {
        hub,
        page,
        tabs,
        active,
        back,
        forward,
        left,
        filter,
        search_by,
        contents,
        found,
        found_for,
        folded,
        expanded,
        panel,
        todo_who,
        todo_text,
        problem_text,
        todo_focus,
        glossary_at,
        er_filters,
        sections,
        worksets,
        stars,
        star_groups,
        starred_only,
        settings,
        layout,
        sash,
        notice,
        files,
        loading,
        by_name,
        by_text,
        listing,
        file_line,
    });
    let controls = use_context_provider(|| Controls {
        menu: Signal::new(None),
        dialog: Signal::new(None),
        actions: Signal::new(None),
        dragged: Signal::new(None),
        over: Signal::new(None),
        manage: Signal::new(false),
        themes: Signal::new(false),
        products: Signal::new(None),
        history: Signal::new(None),
        context: Signal::new(None),
        remote: Signal::new(false),
        picker: Signal::new(None),
        tab_drag: Signal::new(None),
    });
    // The scroll position of the page as it scrolls, for the state saved, and the one to restore once the model is read
    let scroll = use_signal(|| start_tabs[start_active].scroll);
    let mut restore = use_signal(|| Some(start_tabs[start_active].scroll));
    use_saver(state, scroll);
    // The errors of the JavaScript of the page, and the promises it does not handle, to the log
    use_hook(move || {
        spawn(async move {
            let mut errors = document::eval(
                r#"
                window.addEventListener('error', (event) => dioxus.send(`${event.message} at ${event.filename || 'the page'}:${event.lineno || 0}`));
                window.addEventListener('unhandledrejection', (event) => dioxus.send(`a promise not handled: ${event.reason}`));
                await new Promise(() => {});
                "#,
            );
            while let Ok(message) = errors.recv::<String>().await {
                tracing::error!(target: "page", "{message}");
            }
        });
    });
    // The keys of Back and Forward of the system, and Escape, which closes the menus and the dialog of the worksets, wherever the focus is
    use_hook(move || {
        spawn(async move {
            let (back, forward) = (HISTORY_KEYS.back_test, HISTORY_KEYS.forward_test);
            let mut keys = document::eval(&format!(
                r#"
                window.addEventListener('keydown', (event) => {{
                    if ({back}) {{ event.preventDefault(); dioxus.send('back'); }}
                    if ({forward}) {{ event.preventDefault(); dioxus.send('forward'); }}
                    if (event.key === 'Escape') {{ dioxus.send('escape'); }}
                }});
                await new Promise(() => {{}});
                "#
            ));
            while let Ok(key) = keys.recv::<String>().await {
                match key.as_str() {
                    "back" => state.go_back(),
                    "forward" => state.go_forward(),
                    "escape" => {
                        controls.close_menus();
                        let mut dialog = controls.dialog;
                        dialog.set(None);
                        let mut picker = controls.picker;
                        picker.set(None);
                    }
                    _ => {}
                }
            }
        });
    });
    // Find in the page, Ctrl+F, and the search of the tree by contents, Ctrl+Shift+F
    find::use_find(state);
    // The diagrams of Mermaid in the pages, Mermaid sent to the page when one first shows
    diagrams::use_diagrams(state);
    // The ER diagrams of the models, in their pages and in their windows
    er::use_er(state);
    // The zoom of the windows, Ctrl and +, -, or 0, or the wheel, and the bubble that shows it
    let zoom_asked = zoom::use_window_zoom(state);
    let zoom = use_memo(move || state.settings.read().zoom);
    use_hook(move || {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<Arc<Hub>>();
        let (changes, mut changed) = tokio::sync::mpsc::unbounded_channel::<Vec<PathBuf>>();
        let root = crate::ROOT.get().cloned().expect("ROOT is set before launch");
        std::thread::spawn(move || crate::watch::run(root, sender, changes));
        // A folder or a file of a project that changed is read again, a folder when what it holds changed
        let mut files = files;
        let mut file_changes = file_changes;
        spawn(async move {
            while let Some(paths) = changed.recv().await {
                // The list of the files again when one came or went, and a search by contents again when the text of one changed
                let index = (*file_index.peek()).clone();
                if let Some(index) = index {
                    let checked = paths.clone();
                    let (stale, touched) = tokio::task::spawn_blocking(move || (index.stale(&checked), index.touches(&checked))).await.unwrap_or((false, false));
                    if stale {
                        reindex(hub, file_index);
                    } else if touched {
                        *file_changes.write() += 1;
                    }
                }
                let stale: Vec<PathBuf> = {
                    let read = files.peek();
                    paths.iter().flat_map(|path| [Some(path.clone()), path.parent().map(Path::to_path_buf)]).flatten().filter(|path| read.contains_key(path)).collect()
                };
                if !stale.is_empty() {
                    let mut write = files.write();
                    for path in stale {
                        write.remove(&path);
                    }
                }
            }
        });
        let mut hub = hub;
        let mut notice = notice;
        spawn(async move {
            while let Some(next) = receiver.recv().await {
                // A product written in a version of the format newer than uspecsui reads says so once it is read, and again when its
                // version changes
                let version = |model: &Model| model.product.as_ref().and_then(|product| product.specshub.clone());
                let before = hub.peek().clone();
                let newer = next.products.iter().find(|model| {
                    let was = before.as_ref().map(|before| before.product(&name_of(model)).and_then(|model| version(model)));
                    version(model).as_deref().and_then(version_key) > version_key(SPECSHUB) && was != Some(version(model))
                });
                if let Some(model) = newer {
                    let (product, version) = (product_title(model), version(model).unwrap_or_default());
                    tracing::warn!("{product} is written in SpecsHub {version}; uspecsui reads {SPECSHUB}, and may miss what is new");
                    notice.set(Some(Notice::Format { product, version }));
                }
                hub.set(Some(next));
            }
        });
    });
    // The files of the projects listed again whenever the hub is read again, as a project or its Scope may have changed
    use_effect(move || {
        let _ = hub.read();
        reindex(hub, file_index);
    });
    // The search by contents, of the items and of the files: after a pause in the typing, off the UI thread, the files on threads of
    // their own, their results taken as they come; each change of the text, of the hub, of the files listed, or of their text, stopping
    // the search running; what the last search found stays until this one finds, so that the tree does not flicker as one types
    use_effect(move || {
        let text = contents.read().to_lowercase();
        let by = *search_by.read();
        let index = (*file_index.read()).clone();
        let searched_hub = (*hub.read()).clone();
        let _ = file_changes.read();
        let generation = search::GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        let (mut by_text, mut found, mut found_for) = (by_text, found, found_for);
        if by != SearchBy::Contents || text.is_empty() {
            if !found.peek().is_empty() {
                found.set(Arc::new(HashMap::new()));
            }
            if !found_for.peek().is_empty() {
                found_for.set(String::new());
            }
        }
        let index = index.filter(|_| by == SearchBy::Contents && !text.is_empty());
        if index.is_none() && (!by_text.peek().projects.is_empty() || !by_text.peek().text.is_empty()) {
            by_text.set(Arc::new(search::FileFound::default()));
        }
        let Some(searched_hub) = searched_hub.filter(|_| by == SearchBy::Contents && !text.is_empty()) else { return };
        spawn(async move {
            tokio::time::sleep(SEARCH_PAUSE).await;
            if search::GENERATION.load(Ordering::Relaxed) != generation {
                return;
            }
            let mut batches = index.map(|index| {
                let (sender, batches) = tokio::sync::mpsc::unbounded_channel::<search::Batch>();
                let searched = text.clone();
                std::thread::spawn(move || search::by_contents(&index, &searched, generation, |batch| {
                    let _ = sender.send(batch);
                }));
                batches
            });
            // The items, on a thread of their own, while the files are searched
            let searched = text.clone();
            let items = tokio::task::spawn_blocking(move || {
                let started = Instant::now();
                let items: HashMap<String, HashMap<usize, Found>> = searched_hub.products.iter().map(|model| (name_of(model), search_contents(model, &searched))).collect();
                tracing::info!("searched the items of {} products for {searched:?} in {:.0} ms", searched_hub.products.len(), started.elapsed().as_secs_f64() * 1000.0);
                items
            })
            .await;
            if search::GENERATION.load(Ordering::Relaxed) != generation {
                return;
            }
            let Ok(items) = items else { return };
            // The files, whole, then what both found, at once, so that the tree is built once a search; what the last search found
            // stays until then
            let mut files = None;
            if let Some(batches) = batches.as_mut() {
                let mut found_files = search::FileFound::new(&text, generation);
                while let Some(batch) = batches.recv().await {
                    if search::GENERATION.load(Ordering::Relaxed) != generation {
                        return;
                    }
                    match batch {
                        search::Batch::Hits(hits) => found_files.take(hits),
                        search::Batch::Done { capped } => {
                            found_files.done = true;
                            found_files.capped = capped;
                            break;
                        }
                    }
                }
                if !found_files.done {
                    return;
                }
                files = Some(found_files);
            }
            if search::GENERATION.load(Ordering::Relaxed) != generation {
                return;
            }
            found.set(Arc::new(items));
            found_for.set(text.clone());
            if let Some(files) = files {
                by_text.set(Arc::new(files));
            }
        });
    });
    // The page opened, from a link, the browser, or --open: its groups open down to it, and it scrolls into view
    use_effect(move || {
        let page = state.page.read().clone();
        let Some(hub) = (*state.hub.read()).clone() else { return };
        // --open with the path of a folder, a group, or a Feature opens its page, and with `glossary` the glossary
        if let Page::Item(key) = &page
            && hub.item(key).is_none()
            && hub.resolve(key).is_some_and(|(model, path)| (path == GLOSSARY && model.glossary.is_some()) || find_group(&groups(model), path).is_some())
        {
            state.replace_active(Page::Collection(key.clone()));
            return;
        }
        // A tab whose product, item, folder, group, or Feature is gone, such as by a switch of the branch, is dropped, and the tab used
        // before it becomes active, or, with none left, the Product page of the first product; the Product page of the first product,
        // with nothing saved, takes its name, so that the switch of the tree names it
        let first = hub.products.first().map(|model| name_of(model)).unwrap_or_default();
        let named = |page: &Page| match page {
            Page::Product(name) if name.is_empty() => Page::Product(first.clone()),
            _ => page.clone(),
        };
        if state.tabs.peek().iter().any(|tab| !exists(&hub, &tab.page) || named(&tab.page) != tab.page) {
            let mut tabs = state.tabs;
            let mut tabs = tabs.write();
            tabs.retain(|tab| exists(&hub, &tab.page));
            let mut seen: Vec<Page> = Vec::new();
            tabs.retain_mut(|tab| {
                tab.page = named(&tab.page);
                let again = seen.contains(&tab.page);
                seen.push(tab.page.clone());
                !again
            });
            if tabs.is_empty() {
                tabs.push(state::EditorTab { page: Page::Product(first.clone()), scroll: 0.0, preview: true, pinned: false, used: next_use() });
            }
            let at = tabs
                .iter()
                .position(|tab| tab.page == named(&page))
                .unwrap_or_else(|| tabs.iter().enumerate().max_by_key(|(_, tab)| tab.used).map_or(0, |(at, _)| at));
            let (next, top) = (tabs[at].page.clone(), tabs[at].scroll);
            drop(tabs);
            let mut active = state.active;
            active.set(at);
            if next != page {
                let mut current = state.page;
                current.set(next);
                if !exists(&hub, &page) {
                    restore.write().take();
                    scroll_page_to(top);
                }
                return;
            }
        }
        // The page saved by the last run, once, at its scroll position
        if let Some(top) = restore.write().take() {
            scroll_page_to(top);
        }
        let mut expanded = state.expanded;
        // The groups down to it open, and the sections and the kinds of the Library down to it, and the elements of a model over it, closed
        // by a key of their own, too
        let mut shown = reveal(&hub, &page);
        let folder = open_folder.peek().clone();
        if let Some(folder) = folder
            && hub.workspace.is_some()
        {
            shown.extend(hubtree::hub_reveal(&hub, &folder));
            open_folder.set(None);
        }
        let missing: Vec<String> = shown.iter().filter(|key| !expanded.peek().contains(*key)).cloned().collect();
        let closed: Vec<String> = shown.iter().chain(&over_page(&hub, &page)).map(|key| format!("{CLOSED}{key}")).filter(|key| expanded.peek().contains(key)).collect();
        if !missing.is_empty() || !closed.is_empty() {
            let mut expanded = expanded.write();
            expanded.extend(missing);
            for key in closed {
                expanded.remove(&key);
            }
        }
        let _ = document::eval("setTimeout(() => document.querySelector('.browser .sh-row.sel')?.scrollIntoView({ block: 'nearest' }), 60);");
    });
    // The sizes that the sashes set, as the page reads them: the panel takes a third of the editor area until its sash is dragged
    let sizes = *state.layout.read();
    let panel_height = sizes.panel.map(|height| format!("--panel-h: {height}px")).unwrap_or_default();
    let dragged = *state.sash.read();

    rsx! {
        div {
            class: "app",
            // The back and forward buttons of a mouse; a workset dragged and let go of anywhere else stays where it was; a sash let go of
            // before the cover of its drag is drawn stops there
            onmouseup: move |event| {
                match event.trigger_button() {
                    Some(MouseButton::Fourth) => state.go_back(),
                    Some(MouseButton::Fifth) => state.go_forward(),
                    _ => {}
                }
                controls.end_drag();
                if state.sash.peek().is_some() {
                    state.end_sash();
                }
            },
            // A click anywhere else closes the menu Worksets and the menu of a right click
            onclick: move |_| controls.close_menus(),
            Header {}
            // The Activity Bar, then the side bar and its sash, unless the Specifications Hub icon hid them, then the editor
            div { class: if sizes.sidebar_hidden { "body bare" } else { "body" }, style: "--sidebar-w: {sizes.sidebar}px",
                ActivityBar {}
                if !sizes.sidebar_hidden {
                    nav { class: "browser", Browser {} }
                    SashHandle { sash: Sash::Side }
                }
                div { class: "editor", style: "{panel_height}",
                    EditorTabs {}
                    // A right click on the page shows its menu, Back and Forward; with Shift, the menu of the webview, as a browser lets
                    // it, which a debug build has, with Inspect Element
                    main {
                        class: "page",
                        oncontextmenu: move |event| {
                            if event.modifiers().shift() {
                                return;
                            }
                            event.prevent_default();
                            let (page, point) = (state.page.peek().clone(), event.client_coordinates());
                            open_context(controls, point.x, point.y, page, MenuOn::Page);
                        },
                        PageView {}
                    }
                    Panel {}
                }
            }
            // While a sash drags, a cover over the window takes the pointer, so that nothing under it hovers or selects; a button let go
            // of outside the window ends the drag when the pointer comes back
            if let Some(drag) = dragged {
                div {
                    class: if drag.sash == Sash::Side { "sash-cover ew" } else { "sash-cover ns" },
                    onmousemove: move |event| {
                        if !event.held_buttons().contains(MouseButton::Primary) {
                            state.end_sash();
                            return;
                        }
                        let at = event.client_coordinates();
                        state.drag_sash(at.x, at.y);
                    },
                    onmouseup: move |_| state.end_sash(),
                }
            }
            WorksetActions {}
            HistoryMenu {}
            PageMenu {}
            WorksetDialog {}
            RemotePicker {}
            ManageMenu {}
            Notification {}
            ZoomBubble { zoom, asked: zoom_asked, on_step: move |step| zoom_by(state, step) }
        }
    }
}
