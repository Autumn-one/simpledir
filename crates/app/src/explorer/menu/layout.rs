//! Sizing the inline Windows section of a classic context menu.

use std::collections::VecDeque;

use gpui::{Pixels, px};

use super::{ContextMenu, MenuEntry};
use crate::popup::PopupState;
use crate::theme;

/// Logical row counts can be reused at a different display scale or UI text size.
#[derive(Clone, Copy, Default)]
struct Rows {
    items: f32,
    separators: f32,
}

impl Rows {
    fn count(entries: &[MenuEntry]) -> Self {
        let mut rows = Self::default();
        for entry in entries {
            if matches!(entry, MenuEntry::Separator) {
                rows.separators += 1.;
            } else {
                rows.items += 1.;
            }
        }
        rows
    }

    fn height(self) -> Pixels {
        theme::h_ctl_xs() * self.items + separator_height() * self.separators
    }
}

fn separator_height() -> Pixels {
    px(1.) + theme::s_2() * 2.
}

/// Recent successful top-level reads in this pane. Never keeps paths or shell commands.
#[derive(Default)]
pub(super) struct MenuHeights(VecDeque<(String, Rows)>);

impl MenuHeights {
    fn kind(menu: &ContextMenu) -> Option<String> {
        if menu.extended || menu.targets.len() > 1 {
            return None;
        }
        crate::shell::item_kind_known(menu.targets.first(), menu.targets.is_empty())
    }

    pub(super) fn section(&self, menu: &ContextMenu) -> InlineShell {
        let sample = Self::kind(menu).and_then(|kind| {
            self.0
                .iter()
                .find(|(k, _)| *k == kind)
                .map(|(_, rows)| *rows)
        });
        InlineShell {
            start: menu.entries.len(),
            reserve: sample.unwrap_or(Rows {
                items: 7.,
                separators: 0.,
            }),
            height: None,
        }
    }

    pub(super) fn record(&mut self, menu: &ContextMenu, entries: &[MenuEntry]) {
        let Some(kind) = Self::kind(menu) else { return };
        let mut sample = Rows::count(entries);
        // Bound outliers before blending so one unusually long menu cannot dominate later clicks.
        sample.items = sample.items.clamp(1., 16.);
        sample.separators = sample.separators.min(8.);
        if let Some((_, previous)) = self
            .0
            .iter()
            .position(|(k, _)| *k == kind)
            .and_then(|i| self.0.remove(i))
        {
            sample.items = (sample.items + 2. * previous.items) / 3.;
            sample.separators = (sample.separators + 2. * previous.separators) / 3.;
        }
        self.0.push_front((kind, sample));
        self.0.truncate(32);
    }
}

pub(super) struct InlineShell {
    /// First entry of the Windows section, including the separator above it.
    pub(super) start: usize,
    reserve: Rows,
    /// Set only when the shell answered after the root was already drawn.
    pub(super) height: Option<Pixels>,
}

impl InlineShell {
    pub(super) fn pending_height(&self, menu: &ContextMenu, popup: &PopupState) -> Pixels {
        let built_in =
            menu.style.top_inset() * 2. + Rows::count(&menu.entries[..self.start]).height();
        let reserve = self
            .reserve
            .height()
            .clamp(theme::h_ctl_xs(), theme::h_ctl_xs() * 16.)
            + if self.start == 0 {
                px(0.)
            } else {
                separator_height()
            };
        let (above, below) = popup.room_around_y(menu.at.1);
        // Only spare space on one side can be reserved. A tall built-in menu still uses the
        // normal work-area cap and placement even when it already spans the pointer.
        (built_in + reserve.min((above.max(below) - built_in).max(px(0.)))).min(popup.max_height())
    }
}

impl ContextMenu {
    /// Decide once, as the top-level results arrive. A downward menu can extend its bottom
    /// without moving any existing row or changing the parent's edge beside an open submenu.
    pub(super) fn fit_inline_commands(&mut self) {
        let Some(section) = &mut self.inline_shell else {
            return;
        };
        let geometry = self.geometry.borrow();
        let Some(bounds) = geometry.panels.get(&0) else {
            return;
        };
        let Some(popup) = self.popups.first().map(|level| &level.state) else {
            return;
        };
        let first = bounds.size.height;
        let down = popup.placed().is_some_and(|rect| rect.top == self.at.1);
        let scrolled = self
            .scrolls
            .borrow()
            .first()
            .is_some_and(|s| s.offset().y != px(0.));
        section.height = Some(
            if down && !geometry.root_interacted && self.open.is_empty() && !scrolled {
                let natural = self.style.top_inset() * 2. + Rows::count(&self.entries).height();
                let (_, below) = popup.room_around_y(self.at.1);
                first.max(natural.min(below).min(popup.max_height()))
            } else {
                first
            },
        );
    }
}
