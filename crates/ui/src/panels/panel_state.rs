use dioxus::prelude::*;

use crate::url_state::use_url_state;
use crate::{RightPanelState, Tab, UrlState};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Side {
    Left,
    Right,
}

/// Reads, opens, and closes the side panels, whose state is in the URL.
#[derive(Clone, Copy)]
pub(crate) struct PanelState {
    url_state: ReadSignal<UrlState>,
}

pub(crate) fn use_panel_state() -> PanelState {
    PanelState {
        url_state: use_url_state(),
    }
}

impl PanelState {
    /// `None` leaves it to the width of the window. At `/`, the list is open unless the URL closes it.
    pub fn is_open(self, side: Side) -> Option<bool> {
        let UrlState { session, panels } = &*self.url_state.read();
        match side {
            Side::Left if session.is_none() => panels.left.or(Some(true)),
            Side::Left => panels.left,
            Side::Right => panels.right.map(|right| right != RightPanelState::Closed),
        }
    }

    pub fn open(self, side: Side) {
        navigator().push(self.url_with(side, Some(true)));
    }

    pub fn close(self, side: Side) {
        navigator().push(self.url_with(side, Some(false)));
    }

    pub(super) fn url_with(self, side: Side, is_open: Option<bool>) -> String {
        let mut url_state = self.url_state.cloned();
        match side {
            Side::Left => url_state.panels.left = is_open,
            Side::Right => {
                // The open file belongs to the panel.
                url_state.panels.file = None;
                url_state.panels.right = is_open.map(|is_open| {
                    if is_open {
                        RightPanelState::Open(Tab::Details)
                    } else {
                        RightPanelState::Closed
                    }
                });
            }
        }
        url_state.to_string()
    }
}
