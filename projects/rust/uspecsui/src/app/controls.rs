//! What the window has open beside its State: its menus, its dialog, what a drag moves, and its sashes.

use super::*;

/// What the window has open, beside its State: its menus, the dialog of a workset, the palette of Open on Remote From…, and what a drag
/// moves, a workset or a tab, with where it would go.
#[derive(Clone, Copy)]
pub(super) struct Controls {
    /// The menu Worksets, open at a point of the window.
    pub(super) menu: Signal<Option<(f64, f64)>>,
    /// The menu of a right click: the workset, and the point of the window clicked.
    pub(super) actions: Signal<Option<(At, f64, f64)>>,
    pub(super) dialog: Signal<Option<Dialog>>,
    /// The workset pressed, which a drag moves; it shows as dragged only once over another place.
    pub(super) dragged: Signal<Option<(Place, usize)>>,
    /// Where the workset dragged would go: before a workset, or at the end of a place.
    pub(super) over: Signal<Option<(Place, Option<usize>)>>,
    /// The Manage menu of the gear, open, and its submenu Themes, open.
    pub(super) manage: Signal<bool>,
    pub(super) themes: Signal<bool>,
    /// The menu of the switch of the product shown, open at a point of the window.
    pub(super) products: Signal<Option<(f64, f64)>>,
    /// The list of the history, Back or Forward, open under its button, at the left of the button.
    pub(super) history: Signal<Option<(Direction, f64)>>,
    /// The menu of a right click, on the page or on a row of the tree, and its submenu Open on Remote (Web), open.
    pub(super) context: Signal<Option<ContextMenu>>,
    pub(super) remote: Signal<bool>,
    /// The palette of Open on Remote From…, open.
    pub(super) picker: Signal<Option<Picker>>,
    /// The tab pressed, which a drag moves, and the tab it is over, by their positions.
    pub(super) tab_drag: Signal<Option<(usize, Option<usize>)>>,
}

impl Controls {
    pub(super) fn close_menus(mut self) {
        if self.menu.peek().is_some() {
            self.menu.set(None);
        }
        if self.actions.peek().is_some() {
            self.actions.set(None);
        }
        if *self.manage.peek() {
            self.manage.set(false);
        }
        if *self.themes.peek() {
            self.themes.set(false);
        }
        if self.products.peek().is_some() {
            self.products.set(None);
        }
        if self.history.peek().is_some() {
            self.history.set(None);
        }
        if self.context.peek().is_some() {
            self.context.set(None);
        }
        if *self.remote.peek() {
            self.remote.set(false);
        }
    }

    pub(super) fn end_drag(mut self) {
        if self.tab_drag.peek().is_some() {
            self.tab_drag.set(None);
        }
        if self.dragged.peek().is_some() {
            self.dragged.set(None);
        }
        if self.over.peek().is_some() {
            self.over.set(None);
        }
    }
}

/// The sashes: between the side bar and the editor, and between the editor and the panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sash {
    Side,
    Panel,
}

/// A sash being dragged: where the pointer started, on the axis of the sash, and, once measured on the page, the size its part started
/// from and the largest it may take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SashDrag {
    pub(super) sash: Sash,
    pub(super) from: f64,
    pub(super) size: Option<(f64, f64)>,
}

/// The least a side bar, a panel, and the editor above a panel may take, and the width of a sash, in pixels of the page.
pub(super) const SIDEBAR_MIN: f64 = 170.0;
pub(super) const PANEL_MIN: f64 = 100.0;
pub(super) const EDITOR_MIN: f64 = 160.0;
pub(super) const SASH: f64 = 6.0;
