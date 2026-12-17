//! The pages that are gone while the window is open, as a switch of the branch takes many at once: their tabs, which close and come back
//! with them, and the steps of the history, which skip them.

use super::*;

/// A tab closed as its page is gone, as it was, and the pages of the tabs before it then, from the left, which say where it goes back.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Gone {
    tab: state::EditorTab,
    before: Vec<Page>,
}

/// Takes the tabs whose pages are gone out of the tabs, into those `gone`.
pub(super) fn take_gone(tabs: &mut Vec<state::EditorTab>, gone: &mut Vec<Gone>, exists: impl Fn(&Page) -> bool) {
    let pages: Vec<Page> = tabs.iter().map(|tab| tab.page.clone()).collect();
    let mut position = 0;
    tabs.retain(|tab| {
        let at = position;
        position += 1;
        if exists(&tab.page) {
            return true;
        }
        gone.retain(|other| other.tab.page != tab.page);
        gone.push(Gone { tab: tab.clone(), before: pages[..at].to_vec() });
        false
    });
}

/// Puts the tabs whose pages came back where they were: after the nearest tab before it that is still open, the tabs pinned first; none
/// for a page that a tab has by now. One tab is the preview tab at most, so a preview tab that comes back beside another is a regular one.
pub(super) fn bring_back(tabs: &mut Vec<state::EditorTab>, gone: &mut Vec<Gone>, exists: impl Fn(&Page) -> bool) {
    let (back, still): (Vec<Gone>, Vec<Gone>) = std::mem::take(gone).into_iter().partition(|one| exists(&one.tab.page));
    *gone = still;
    for Gone { mut tab, before } in back {
        if tabs.iter().any(|other| other.page == tab.page) {
            continue;
        }
        tab.preview &= !tabs.iter().any(|other| other.preview);
        let pinned = tabs.iter().take_while(|other| other.pinned).count();
        let after = before.iter().rev().find_map(|page| tabs.iter().position(|other| other.page == *page)).map_or(0, |at| at + 1);
        let at = if tab.pinned { after.min(pinned) } else { after.max(pinned) };
        tabs.insert(at, tab);
    }
}

/// The steps of a stack of the history, its last entry the nearest, that lead to a page that is there, each the number of entries from
/// its end; one that shows the page that the step before it shows, or the first one the page open, leads nowhere, as when a page between
/// them is gone.
pub(super) fn reachable(stack: &[Entry], open: &Page, exists: impl Fn(&Page) -> bool) -> Vec<usize> {
    let mut last = open;
    let mut steps = Vec::new();
    for (at, entry) in stack.iter().rev().enumerate() {
        if entry.page != *last && exists(&entry.page) {
            steps.push(at + 1);
            last = &entry.page;
        }
    }
    steps
}
