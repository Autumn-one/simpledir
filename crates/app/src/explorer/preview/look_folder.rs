//! Selection and file actions for the contents of a folder shown in Quick Look.

use std::path::PathBuf;
use std::sync::Arc;

use arke_core::{Entry, Selection};
use gpui::{
    AnyElement, ClickEvent, Context, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, canvas, div, prelude::*,
};

use super::super::marquee::Marquee;
use super::{Preview, PreviewBody, PreviewEvent, PreviewPane};
use crate::a11y::A11yExt as _;
use crate::theme;

#[derive(Default)]
pub(super) struct LookFolder {
    selection: Selection,
    marquee: Option<Marquee>,
}

impl LookFolder {
    pub(super) fn cancel_drag(&mut self) {
        self.marquee = None;
    }

    pub(super) fn count(&self) -> usize {
        self.selection.len()
    }

    pub(super) fn retain_visible(&mut self, entries: &[Entry]) {
        self.selection.retain_visible(entries);
    }
}

impl PreviewPane {
    pub(in crate::explorer) fn look_folder_active(&self) -> bool {
        self.props.look_open && self.preview.as_ref().is_some_and(|p| p.entry.is_dir_like())
    }

    fn look_folder_entries(&self) -> Option<&Arc<Vec<Entry>>> {
        match &self.preview.as_ref()?.body {
            PreviewBody::Folder { entries, .. } if self.props.look_open => Some(entries),
            _ => None,
        }
    }

    pub(in crate::explorer) fn look_select_all(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(entries) = self.look_folder_entries().cloned() {
            self.look_folder.selection.select_all(&entries);
            cx.notify();
        }
        self.look_folder_active()
    }

    /// An empty selection in a folder preview must not target the list behind it.
    pub(crate) fn look_targets(&self) -> Option<Vec<(PathBuf, &Entry)>> {
        self.look_folder_active().then(|| {
            let (Some(preview), Some(entries)) = (&self.preview, self.look_folder_entries()) else {
                return Vec::new();
            };
            entries
                .iter()
                .filter(|entry| self.look_folder.selection.contains(&entry.name))
                .map(|entry| (preview.path.join(&*entry.name), entry))
                .collect()
        })
    }

    pub(in crate::explorer) fn look_open_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(targets) = self.look_targets() else {
            return false;
        };
        let focus = self.look_folder.selection.cursor_name();
        let target = targets
            .iter()
            .find(|(_, entry)| Some(&entry.name) == focus)
            .or_else(|| targets.first())
            .map(|(path, entry)| (path.clone(), entry.is_dir_like()));
        let files: Vec<_> = targets
            .into_iter()
            .filter_map(|(path, entry)| (!entry.is_dir_like()).then_some(path))
            .collect();
        if files.len() > 1 {
            cx.emit(PreviewEvent::OpenLookFiles(files));
        } else if let Some((path, is_dir)) = target {
            cx.emit(PreviewEvent::Open {
                path,
                is_dir,
                close_look: true,
            });
        } else {
            self.look_open(cx);
        }
        true
    }

    pub(super) fn look_folder_list(
        &self,
        entries: &[Entry],
        total: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scroll = &self.previewer.look_scroll;
        let start = cx.listener(Self::look_marquee_down);
        let list = Self::folder_list_at(
            entries,
            total,
            Some(self.doc_zoom()),
            scroll,
            |d| {
                d.debug_selector(|| "ql-folder".into())
                    .role(gpui::Role::List)
                    .px(theme::s_8())
                    .gap(theme::s_2())
                    .on_mouse_down(MouseButton::Left, start)
            },
            |row, ix, entry| {
                let selected = self.look_folder.selection.contains(&entry.name);
                row.debug_selector(move || format!("ql-folder-row-{ix}"))
                    .a11y_lazy(gpui::Role::ListItem, || entry.name.to_string())
                    .aria_selected(selected)
                    .cursor_pointer()
                    .when(selected, |d| d.bg(theme::list_selection(true)))
                    .when(!selected, |d| d.hover(|s| s.bg(theme::wash())))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            this.look_folder_right_click(ix, e, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                        this.look_folder_click(ix, e, cx);
                        cx.stop_propagation();
                    }))
            },
        );
        Self::with_preview_scrollbar(
            div()
                .relative()
                .size_full()
                .overflow_hidden()
                .child(list)
                .children(self.look_marquee_layer(cx))
                .into_any_element(),
            scroll,
            &self.previewer.look_scrollbar,
        )
    }

    fn look_folder_click(&mut self, ix: usize, e: &ClickEvent, cx: &mut Context<Self>) {
        let Some(entries) = self.look_folder_entries().cloned() else {
            return;
        };
        let modifiers = e.modifiers();
        let selection = &mut self.look_folder.selection;
        if modifiers.shift {
            selection.extend_to(&entries, ix, modifiers.control);
        } else if modifiers.control {
            selection.toggle(&entries, ix);
        } else {
            selection.select_only(&entries, ix);
            if e.click_count() == 2
                && let Some(entry) = entries.get(ix)
                && let Some(Preview { path, .. }) = &self.preview
            {
                cx.emit(PreviewEvent::Open {
                    path: path.join(&*entry.name),
                    is_dir: entry.is_dir_like(),
                    close_look: true,
                });
            }
        }
        cx.notify();
    }

    fn look_folder_right_click(&mut self, ix: usize, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let Some(entries) = self.look_folder_entries().cloned() else {
            return;
        };
        let Some(entry) = entries.get(ix) else {
            return;
        };
        if !self.look_folder.selection.contains(&entry.name) {
            self.look_folder.selection.select_only(&entries, ix);
        }
        self.look_folder.cancel_drag();
        cx.emit(PreviewEvent::OpenLookMenu(e.position));
        cx.notify();
    }

    fn look_marquee_down(
        &mut self,
        e: &MouseDownEvent,
        _: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.look_folder_entries().is_none() {
            return;
        }
        let selection = &mut self.look_folder.selection;
        if !e.modifiers.control {
            selection.clear();
        }
        self.look_folder.marquee = Some(Marquee::new(
            e.position,
            self.previewer.look_scroll.offset(),
            selection.names().cloned().collect(),
        ));
        cx.stop_propagation();
        cx.notify();
    }

    fn look_marquee_move(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(entries) = self.look_folder_entries().cloned() else {
            return;
        };
        let Some(drag) = &mut self.look_folder.marquee else {
            return;
        };
        let scroll = &self.previewer.look_scroll;
        if !drag.move_to(e.position, scroll.offset(), cx.drag_threshold()) {
            return;
        }
        Marquee::scroll_at_edge(scroll, e.position, scroll.bounds());
        let area = drag.area(scroll.offset());
        let hits = entries.iter().enumerate().filter_map(|(ix, entry)| {
            let row = scroll.bounds_for_item(ix)?;
            (area.left() <= row.right()
                && row.left() <= area.right()
                && area.top() < row.bottom()
                && row.top() < area.bottom())
            .then(|| Arc::clone(&entry.name))
        });
        let mut last = None;
        let selection = &mut self.look_folder.selection;
        selection.select_names(drag.base.iter().cloned().chain(hits.inspect(|name| {
            last = Some(Arc::clone(name));
        })));
        if last.is_some() {
            selection.set_cursor_name(last);
        }
        cx.notify();
    }

    fn look_marquee_layer(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let Some(drag) = &self.look_folder.marquee else {
            return Vec::new();
        };
        let this = cx.entity();
        let capture = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let target = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        target.update(cx, |this, cx| {
                            if e.pressed_button == Some(MouseButton::Left) {
                                this.look_marquee_move(e, cx);
                            } else {
                                this.look_marquee_up(cx);
                            }
                        });
                    }
                });
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                        this.update(cx, Self::look_marquee_up);
                    }
                });
            },
        );
        let scroll = &self.previewer.look_scroll;
        let mut layers = vec![capture.absolute().size_full().into_any_element()];
        layers.extend(drag.render_box(scroll.offset(), scroll.bounds().origin));
        layers
    }

    fn look_marquee_up(&mut self, cx: &mut Context<Self>) {
        if self.look_folder.marquee.take().is_some() {
            cx.notify();
        }
    }
}
