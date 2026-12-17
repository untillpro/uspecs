//! The browser of the side bar, `Browser`, with its sections, its bar, and its search box; and the lines found that its tree shows.

use super::*;

/// The time of a build of the tree, logged when it is dropped, if it filters.
struct Timed(Instant, bool);

impl Drop for Timed {
    fn drop(&mut self) {
        if self.1 {
            tracing::info!("built the tree in {:.0} ms", self.0.elapsed().as_secs_f64() * 1000.0);
        }
    }
}

#[component]
pub(in crate::app) fn Browser() -> Element {
    let state = use_context::<State>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! { p { class: "status", "Reading..." } };
    };
    let page = state.page.read().clone();
    if hub.products.is_empty() && hub.workspace.is_none() {
        return rsx! { p { class: "status", "No product in this folder." } };
    }
    let stars = state.stars.read().clone();
    let star_groups = state.star_groups.read().clone();
    let starred_only = *state.starred_only.read();
    let by = *state.search_by.read();
    // The workset shown, whose items and groups the tree shows, with Starred only, if on
    let shown_set = state.worksets.read().shown().cloned();
    let filter = tree_filter(state);
    // How long the tree takes to build while it filters, in the log
    let _timed = Timed(Instant::now(), !filter.text.is_empty());
    // The lines found shown, SHOWN_LINES at most, counted as the rows are built, in the order of the tree
    LINES_LEFT.with(|left| left.set(SHOWN_LINES));
    LINES_HIDDEN.with(|hidden| hidden.set(0));
    let expanded = state.expanded.read().clone();
    let folded = state.folded.read().clone();
    // Every product of the hub, each a row of its own under Products, its collections under it
    let models: Vec<Arc<Model>> = hub.products.clone();
    let names: Vec<String> = models.iter().map(|model| name_of(model)).collect();
    let groups: Vec<Group> = models.iter().map(|model| product_group(model)).collect();
    let all_badges: Vec<Badges> = models.iter().map(|model| badges(model)).collect();
    let views: Vec<View> = (0..models.len())
        .map(|at| View {
            model: &models[at],
            product: &names[at],
            state,
            filter: &filter,
            page: &page,
            expanded: &expanded,
            folded: &folded,
            badges: &all_badges[at],
            stars: &stars,
            star_groups: &star_groups,
        })
        .collect();
    let filtering = filter.active();
    // The sections of the specifications hub show what matches the text of Names, and, with Starred only or a workset shown, what each holds,
    // the Library, a rule set, a rule, a deliverable, or a project, with what is under it
    let listed: Option<Vec<BTreeSet<String>>> = {
        let sets: Vec<BTreeSet<String>> = [&filter.starred, &filter.workset].into_iter().flatten().map(|(items, _)| hub_stars(items)).collect();
        (!sets.is_empty()).then_some(sets)
    };
    // The files of the projects that match: by names, those whose names hold the text; by contents, those whose text does, found so
    // far, the search running on threads of its own
    let file_found: Arc<crate::search::FileFound> = match by {
        SearchBy::Names => state.by_name.read().clone(),
        SearchBy::Contents => state.by_text.read().clone(),
    };
    let contents = by == SearchBy::Contents && !filter.text.is_empty();
    let hub_view = hub.workspace.as_ref().map(|workspace| HubView {
        workspace,
        state,
        page: &page,
        expanded: &expanded,
        text: if by == SearchBy::Names { filter.text.clone() } else { String::new() },
        stars: hub_stars(&stars),
        listed: listed.clone(),
        files: if filter.text.is_empty() { Arc::default() } else { file_found.clone() },
        contents,
        docs: if contents { state.found_docs.read().clone() } else { Arc::default() },
        searched: filter.text.clone(),
        questions: spec_counts(&hub, workspace.marks.iter().map(|mark| &mark.spec)),
        problems: spec_counts(&hub, workspace.problems.iter().map(|one| &one.spec)),
    });
    // The count at the end of the box: the rows that match, by names; the matches and the items, by contents
    let mut rows = 0;
    let mut shown = false;
    for (view, group) in views.iter().zip(&groups) {
        let found = visible(view, group, Within::default());
        rows += found.items + found.groups;
        shown |= found.shown;
    }
    let products_shown = !models.is_empty() && (!filtering || shown);
    let hub_rows = hub_view.as_ref().map_or(0, HubView::matches);
    let (files, lines) = if hub_view.is_some() && !filter.text.is_empty() { (file_found.files(), file_found.lines()) } else { (0, 0) };
    shown |= hub_rows > 0 || files > 0;
    // With Starred only or a workset, what of the specifications hub each holds shows, the Library, a section, a deliverable, or a project
    shown |= hub_view.is_some() && filter.text.is_empty() && listed.as_ref().is_some_and(|sets| sets.iter().all(|set| !set.is_empty()));
    // The files counted apart, `+` when the search stopped at its limit
    let more = if file_found.capped { "+" } else { "" };
    let files_words = if files == 1 { "file" } else { "files" };
    let count = match by {
        SearchBy::Names if files > 0 => format!("{} · {files}{more} {files_words}", rows + hub_rows),
        SearchBy::Names => format!("{}", rows + hub_rows),
        SearchBy::Contents => {
            let docs = hub_view.iter().flat_map(|view| view.docs.values());
            let matches: usize = filter.found.values().flat_map(|found| found.values()).chain(docs).map(|found| found.matches(&filter.text)).sum();
            let rows = rows + hub_rows;
            // The files of a specifications hub alone, as a product alone has no projects
            if hub_view.is_some() { format!("{matches} in {rows} items · {lines}{more} in {files} {files_words}") } else { format!("{matches} in {rows} items") }
        }
    };
    let mut search_by = state.search_by;
    // Collapse all, on the row of the hub: every row closed but the sections and the kinds of the Library, which keep how they are
    let collapse_all = move |_| state.collapse_all();
    let mut only = state.starred_only;
    let only_class = if starred_only { "toggle level star-only on" } else { "toggle level star-only" };
    let empty = filtering && !shown;
    let nothing_starred = stars.is_empty() && star_groups.is_empty();
    let empty_set = shown_set.as_ref().filter(|set| set.items.is_empty() && set.groups.is_empty()).map(|set| set.name.clone());
    // The folder icons, muted, or coloured by their realm, as an icon theme colours the types of files
    let tree_class = if state.settings.read().folder_icons == FolderIcons::Realm { "sh-tree tint" } else { "sh-tree" };
    let hub_name = hub_name(&hub);
    let products_open = (filtering || !is_shut(&expanded, &section_key("Products"))) && !models.is_empty();
    // Collapse on the head of Products: every product and every group of one closed
    let products_fold = (products_open && !filtering).then(|| fold_button(state, &expanded, None, std::iter::once(PRODUCT_KEY.to_string()).chain(names.iter().map(|name| format!("{name}:"))).collect(), false, "Products")).flatten();
    let product_rows: Vec<Element> = if products_open { views.iter().zip(&groups).filter(|(view, group)| group_shown(view, group, Within::default())).map(|(view, group)| product_row(view, group)).collect() } else { Vec::new() };
    let hub_sections: Vec<Element> = match (&hub_view, hub.workspace.as_ref()) {
        (Some(view), Some(workspace)) => {
            let mut found = Vec::new();
            if let Some(library) = &workspace.library {
                found.push(library_section(view, library));
            }
            found.push(deliverables_section(view));
            found.push(projects_section(view));
            found
        }
        _ => Vec::new(),
    };
    let hidden = LINES_HIDDEN.with(std::cell::Cell::get);
    rsx! {
        div { class: "tree-bar",
            button {
                class: "{only_class}",
                title: "Starred only: the items starred, and the groups starred, whole, with the groups that hold them",
                aria_label: "Starred only",
                // One of the two is on at a time: Starred only closes the workset shown
                onclick: move |_| {
                    if !starred_only {
                        show(state, None);
                    }
                    only.set(!starred_only);
                },
                {icon(if starred_only { "star-filled" } else { "star" })}
            }
            WorksetBar {}
        }
        // The search, under the worksets: by names, the filter, or by contents, the text of the items
        div { class: "sh-searchbar",
            div { class: "sh-seg", role: "group", aria_label: "Search by",
                button { class: if by == SearchBy::Names { "on" } else { "" }, onclick: move |_| search_by.set(SearchBy::Names), "Names" }
                button { class: if by == SearchBy::Contents { "on" } else { "" }, onclick: move |_| search_by.set(SearchBy::Contents), "Contents" }
            }
            SearchBox { count }
        }
        div { class: "{tree_class}",
            // The hub: its name, and Collapse all
            div { class: "sh-row hub", style: "padding-left: 4px",
                span { class: "fi", {icon("spec-hub")} }
                span { class: "nm", "Specifications Hub" }
                span { class: "hub-name", "{hub_name}" }
                span { class: "end",
                    button {
                        class: "sh-iconbtn collapse",
                        title: "Collapse all: every row closed, but the sections and the kinds of the Library",
                        aria_label: "Collapse all",
                        onclick: collapse_all,
                        {icon("collapse-all")}
                    }
                }
            }
            // The rows, which scroll alone, under the head of the side bar and the line of the hub
            div { class: "sh-tree-rows",
                if empty {
                    p { class: "sh-empty",
                        if let Some(set) = empty_set {
                            "{set} holds nothing yet: open an item, and right click {set} to add it."
                        } else if starred_only && nothing_starred {
                            "Nothing is starred yet: the star of a row, or of a group, stars it."
                        } else {
                            "Nothing matches."
                        }
                    }
                }
                if products_shown {
                    div { class: "group",
                        {section_head(state, "Products", models.len(), products_open, None, false, rsx! { if let Some(fold) = products_fold { {fold} } {section_star(state, "Products", stars.contains(&format!("{HUB_STAR}{PRODUCTS}")))} })}
                        {product_rows.into_iter()}
                    }
                }
                {hub_sections.into_iter()}
                if hidden > 0 {
                    p { class: "sh-more", "{hidden} more lines found, not shown: a longer text finds fewer" }
                }
            }
        }
    }
}

/// The box of the search of the tree, a component of its own, so that a key typed draws it alone, and not the tree: its text, kept by
/// the input as typed, which a redraw never writes back, set by the window only when it clears it or switches Names and Contents; the
/// count of what the last search found; and the bar, while a search by contents runs, or the files are listed, as after opening.
#[component]
fn SearchBox(count: String) -> Element {
    let state = use_context::<State>();
    let by = *state.search_by.read();
    let mut text = if by == SearchBy::Names { state.filter } else { state.contents };
    let typed = text.read().clone();
    let searched = typed.to_lowercase();
    let contents = by == SearchBy::Contents;
    let workspace = state.hub.read().as_ref().is_some_and(|hub| hub.workspace.is_some());
    let items_running = contents && !searched.is_empty() && *state.found_for.read() != searched;
    let files_running = contents && !searched.is_empty() && workspace && state.by_text.read().text != searched;
    let busy = *state.listing.read() || items_running || files_running;
    let placeholder = if by == SearchBy::Names { "Find items, rules, and files by name" } else { "Search the text of the items and the files" };
    // Cleared by the window: the signal, and the input, which keeps what was typed until told
    let clear = move || {
        text.set(String::new());
        let _ = document::eval("const input = document.getElementById('tree-search'); if (input) { input.value = ''; }");
    };
    let mut on_escape = clear;
    let mut on_clear = clear;
    rsx! {
        label { class: if typed.is_empty() { "sh-find" } else { "sh-find has" },
            {icon("filter")}
            input {
                // A new input for each switch of Names and Contents, which starts with the text of its search
                key: "{by:?}",
                id: "tree-search",
                r#type: "text",
                autocomplete: "off",
                spellcheck: "false",
                "writingsuggestions": "false",
                placeholder: "{placeholder}",
                initial_value: "{typed}",
                oninput: move |event| text.set(event.value()),
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        on_escape();
                    }
                },
            }
            if busy {
                span { class: "sh-busy", role: "progressbar", aria_label: "Searching" }
            }
            if !typed.is_empty() {
                span { class: "n", "{count}" }
                button { class: "sh-iconbtn x", title: "Clear", onclick: move |_| on_clear(), {icon("close")} }
            }
        }
    }
}

/// The lines found that the tree shows at most, so that a short text, which finds thousands, builds it fast; the rest counted in a row
/// at its end.
const SHOWN_LINES: usize = 256;

thread_local! {
    /// The lines found that the tree being built may still show, and those it left out, reset as the tree begins.
    static LINES_LEFT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
    static LINES_HIDDEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether a line found is shown, the next of the tree being built, or counted as left out.
pub(in crate::app) fn take_line() -> bool {
    LINES_LEFT.with(|left| {
        if left.get() > 0 {
            left.set(left.get() - 1);
            true
        } else {
            LINES_HIDDEN.with(|hidden| hidden.set(hidden.get() + 1));
            false
        }
    })
}
