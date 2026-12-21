//! The state between runs: what a window keeps of the specification it shows, its tabs, its tree, its sizes, and where it was, saved as it
//! changes, and given back when it opens again.

use super::*;

/// The status that a run saved for this specification, from this checkout or another of its repo, or none; with the folder, the repo,
/// and the path of now, which are its key when it is saved.
pub(super) fn saved_status() -> state::Status {
    let root = crate::ROOT.get().expect("ROOT is set before launch");
    let (repo, path) = crate::REPO.get().cloned().flatten().map_or((None, String::new()), |(repo, path)| (Some(repo), path));
    let found = crate::SAVED.get().and_then(|saved| saved.status(root, repo.as_deref(), &path)).cloned();
    let mut status = state::Status { folder: root.clone(), repo, path, ..found.unwrap_or_default() };
    qualify_status(&mut status, &first_product());
    status
}

/// What the window saves between runs, and when.
#[derive(Clone, Copy)]
pub(super) struct Saver {
    /// The status of the specification, as last changed.
    pub(super) status: Signal<state::Status>,
    /// The window, with its position and its size as it was last neither maximized nor minimized.
    pub(super) window: Signal<Option<state::Window>>,
    /// The sizes that the sashes set.
    pub(super) layout: Signal<state::Layout>,
    /// The save that waits for the changes to stop.
    pub(super) pending: Signal<Option<Task>>,
}

impl Saver {
    /// Saves about a second after the last change, so that a process killed loses little.
    pub(super) fn schedule(mut self) {
        if let Some(task) = self.pending.take() {
            task.cancel();
        }
        let task = spawn(async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            self.save();
        });
        self.pending.set(Some(task));
    }

    pub(super) fn save(mut self) {
        let window = window_bounds(&dioxus::desktop::window().window, *self.window.peek());
        self.window.set(window);
        state::save(window, *self.layout.peek(), &self.status.peek());
    }
}

/// Puts the window where the last run left it, before it shows, and saves the window and the status of the specification as they
/// change, and when the window closes.
pub(super) fn use_saver(state: State, mut scroll: Signal<f64>) {
    let saved = crate::SAVED.get().and_then(|saved| saved.window);
    let status = use_signal(saved_status);
    let window = use_signal(|| {
        let desktop = dioxus::desktop::window();
        let window = &desktop.window;
        if let Some(saved) = saved {
            if !on_screen(window, saved) {
                center(window);
            }
            if saved.maximized {
                window.set_maximized(true);
            }
        }
        window_bounds(window, saved)
    });
    let pending = use_signal(|| None::<Task>);
    let saver = Saver { status, window, layout: state.layout, pending };
    // For Update and Restart, which saves the window before it ends the run
    use_context_provider(|| saver);
    // The page reports its scroll position as it scrolls, a moment after it stops
    use_hook(move || {
        spawn(async move {
            let mut tops = document::eval(
                r#"
                let timer;
                document.addEventListener('scroll', (event) => {
                    if (!event.target.matches?.('main.page')) return;
                    clearTimeout(timer);
                    timer = setTimeout(() => dioxus.send(event.target.scrollTop), 200);
                }, true);
                await new Promise(() => {});
                "#,
            );
            while let Ok(top) = tops.recv::<f64>().await {
                scroll.set(top);
            }
        });
    });
    use_effect(move || {
        let mut expanded: Vec<String> = state.expanded.read().iter().cloned().collect();
        expanded.sort();
        // The tabs, the active one at the scroll position of the page now
        let active_tab = *state.active.read();
        let mut tabs = state.tabs.read().clone();
        if let Some(tab) = tabs.get_mut(active_tab) {
            tab.scroll = *scroll.read();
        }
        let next = state::Status {
            folder: saver.status.peek().folder.clone(),
            repo: saver.status.peek().repo.clone(),
            path: saver.status.peek().path.clone(),
            page: state.page.read().clone(),
            scroll: *scroll.read(),
            expanded,
            filter: state.filter.read().clone(),
            search: state::Search { by: *state.search_by.read(), contents: state.contents.read().clone() },
            starred_only: *state.starred_only.read(),
            panel: state::Panel {
                tab: *state.panel.read(),
                who: state.todo_who.read().clone(),
                todo_text: state.todo_text.read().clone(),
                problem_text: state.problem_text.read().clone(),
                issue_text: state.issue_text.read().clone(),
            },
            worksets: state.worksets.read().clone(),
            stars: state.stars.read().iter().cloned().collect(),
            star_groups: state.star_groups.read().iter().cloned().collect(),
            left: state.left.read().clone(),
            tabs,
            active_tab,
        };
        let mut status = saver.status;
        status.set(next);
        saver.schedule();
    });
    // The sizes that the sashes set, apart from the status, which a drag would build again at every move
    use_effect(move || {
        let _ = state.layout.read();
        saver.schedule();
    });
    // The events of the main window, not of a window of a page; as it closes, the windows of the pages and of the ER diagrams close with it
    let main = dioxus::desktop::window().window.id();
    use_wry_event_handler(move |event, _| {
        if let tao::event::Event::WindowEvent { event, window_id, .. } = event
            && *window_id == main
        {
            match event {
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => saver.schedule(),
                WindowEvent::CloseRequested => {
                    saver.save();
                    crate::anatomy::close_all();
                    er::close_all();
                }
                _ => {}
            }
        }
    });
}

/// The window to save: its position and its size when it is neither maximized nor minimized; else as it was last so, maximized or not.
pub(super) fn window_bounds(window: &tao::window::Window, last: Option<state::Window>) -> Option<state::Window> {
    if window.is_minimized() {
        return last;
    }
    if window.is_maximized() {
        return last.map(|last| state::Window { maximized: true, ..last });
    }
    let at = window.outer_position().ok()?;
    let size = window.inner_size();
    Some(state::Window { x: at.x, y: at.y, width: size.width, height: size.height, maximized: false })
}

/// Whether the top of a window, where it is dragged from, is on a monitor; a monitor gone, e.g. from a laptop undocked, leaves it on none.
pub(super) fn on_screen(window: &tao::window::Window, saved: state::Window) -> bool {
    let (left, right, top, bottom) = (saved.x, saved.x + saved.width as i32, saved.y, saved.y + 32);
    window.available_monitors().any(|monitor| {
        let (at, size) = (monitor.position(), monitor.size());
        left < at.x + size.width as i32 && right > at.x && top < at.y + size.height as i32 && bottom > at.y
    })
}

/// Gives a window its size of a first run, in the middle of the primary monitor.
pub(super) fn center(window: &tao::window::Window) {
    window.set_inner_size(LogicalSize::new(crate::WINDOW_SIZE.0, crate::WINDOW_SIZE.1));
    let Some(monitor) = window.primary_monitor().or_else(|| window.available_monitors().next()) else { return };
    let (at, area, size) = (monitor.position(), monitor.size(), window.outer_size());
    let x = at.x + (area.width.saturating_sub(size.width) / 2) as i32;
    let y = at.y + (area.height.saturating_sub(size.height) / 2) as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));
}
