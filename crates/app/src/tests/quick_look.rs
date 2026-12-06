//! GPUI tests for Quick Look's selection, wheel and zoom.

use super::*;
use crate::explorer::PreviewBody;
use gpui::{Modifiers, MouseButton, ScrollDelta, ScrollEvent, point, px};

fn previewed(v: &Explorer, cx: &App) -> bool {
    v.preview
        .read(cx)
        .shown()
        .is_some_and(|p| !matches!(p.body, PreviewBody::Loading(_)))
}

/// A folder with a long text file and enough other items for the list to scroll.
fn long_text_folder() -> Arc<FakeFs> {
    let fs = FakeFs::new();
    let mut entries = vec![file("a.txt", 4000)];
    entries.extend((0..200).map(|i| file(&format!("z{i:03}.bin"), 1)));
    fs.insert_dir(r"C:\q", entries);
    let text = (0..400)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    fs.set_content(Path::new(r"C:\q\a.txt"), text.into_bytes());
    fs
}

/// Quick Look open on the long text file.
fn long_text(cx: &mut TestAppContext) -> (Entity<Explorer>, &mut VisualTestContext) {
    let (view, cx) = setup(
        cx,
        long_text_folder(),
        Arc::new(FakeShell::default()),
        r"C:\q",
    );
    wait_until(cx, &view, "load", loaded(r"C:\q"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    cx.simulate_keystrokes("down space");
    wait_until_app(cx, &view, "text previewed", previewed);
    cx.run_until_parked();
    (view, cx)
}

/// The wheel over Quick Look's stage: `lines` (negative = down), with `modifiers`.
fn wheel(cx: &mut VisualTestContext, lines: f32, modifiers: Modifiers) {
    let center = cx
        .debug_bounds("ql-stage")
        .expect("Quick Look should be drawn")
        .center();
    cx.simulate_event(ScrollEvent {
        position: center,
        delta: ScrollDelta::Lines(point(0., lines)),
        modifiers,
        ..ScrollEvent::default()
    });
    cx.run_until_parked();
}

fn ctrl() -> Modifiers {
    Modifiers {
        control: true,
        ..Modifiers::default()
    }
}

fn folder_preview(
    cx: &mut TestAppContext,
    shell: Arc<FakeShell>,
    count: usize,
) -> (Entity<Explorer>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\q", vec![dir("sub"), file("outside.txt", 1)]);
    fs.insert_dir(
        r"C:\q\sub",
        (0..count)
            .map(|i| file(&format!("{i:02}.txt"), 1))
            .collect(),
    );
    let (view, cx) = setup(cx, fs, shell, r"C:\q");
    wait_until(cx, &view, "load", loaded(r"C:\q"));
    cx.simulate_resize(gpui::size(px(1000.), px(680.)));
    cx.simulate_keystrokes("down space");
    wait_until_app(cx, &view, "folder preview", |v, cx| {
        matches!(
            v.preview.read(cx).shown().map(|p| &p.body),
            Some(PreviewBody::Folder { .. })
        )
    });
    cx.run_until_parked();
    (view, cx)
}

fn look_names(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> Vec<String> {
    view.update(cx, |v, cx| {
        v.preview
            .read(cx)
            .look_targets()
            .expect("folder Quick Look")
            .into_iter()
            .map(|(_, entry)| entry.name.to_string())
            .collect()
    })
}

#[gpui::test]
fn quick_look_folder_click_ranges_and_copy_stay_inside_the_preview(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = folder_preview(cx, Arc::clone(&shell), 5);
    let shift = Modifiers {
        shift: true,
        ..Modifiers::none()
    };
    click_drawn_with(cx, "ql-folder-row-0", Modifiers::none());
    assert_eq!(look_names(&view, cx), ["00.txt"]);
    click_drawn_with(cx, "ql-folder-row-3", ctrl());
    assert_eq!(look_names(&view, cx), ["00.txt", "03.txt"]);
    click_drawn_with(cx, "ql-folder-row-0", ctrl());
    assert_eq!(look_names(&view, cx), ["03.txt"]);
    click_drawn_with(cx, "ql-folder-row-2", shift);
    assert_eq!(look_names(&view, cx), ["00.txt", "01.txt", "02.txt"]);
    click_drawn_with(cx, "ql-folder-row-3", ctrl());
    click_drawn_with(
        cx,
        "ql-folder-row-4",
        Modifiers {
            control: true,
            ..shift
        },
    );
    assert_eq!(
        look_names(&view, cx),
        ["00.txt", "01.txt", "02.txt", "03.txt", "04.txt"]
    );

    click_drawn_with(cx, "ql-folder-row-4", Modifiers::none());
    click_drawn_with(cx, "ql-folder-row-3", shift);
    cx.simulate_keystrokes("ctrl-c");
    wait_shell_in(cx, "preview files copied", || {
        shell.clipboard.lock().is_some()
    });
    let clipboard = shell.clipboard.lock().clone().expect("file clipboard").0;
    assert!(!clipboard.cut);
    assert_eq!(
        clipboard.paths,
        [
            PathBuf::from(r"C:\q\sub\03.txt"),
            PathBuf::from(r"C:\q\sub\04.txt")
        ]
    );
    cx.simulate_keystrokes("ctrl-a");
    assert_eq!(look_names(&view, cx).len(), 5);
    cx.simulate_keystrokes("escape space");
    wait_until_app(cx, &view, "folder preview reopened", |v, cx| {
        matches!(
            v.preview.read(cx).shown().map(|p| &p.body),
            Some(PreviewBody::Folder { .. })
        )
    });
    assert!(look_names(&view, cx).is_empty());
    assert_eq!(view.update(cx, |v, _| selected_names(v)), ["sub"]);
    click_drawn_with(cx, "ql-folder-row-2", Modifiers::none());
    click_drawn(cx, "ql-open");
    wait_shell_in(cx, "preview child opened", || {
        !shell.opened.lock().is_empty()
    });
    assert_eq!(*shell.opened.lock(), [PathBuf::from(r"C:\q\sub\02.txt")]);
}

#[gpui::test]
fn quick_look_folder_context_menu_uses_the_preview_selection(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = folder_preview(cx, Arc::clone(&shell), 4);
    screen::connect(cx);
    let menu_window = |cx: &mut VisualTestContext| {
        view.update(cx, |v, _| {
            v.context_menu
                .open
                .as_ref()
                .and_then(|menu| menu.popup_for_test(0))
                .expect("file menu opened")
                .0
        })
    };
    let right_click = |cx: &mut VisualTestContext, row| {
        let at = cx.debug_bounds(row).expect("preview row").center();
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
    };

    click_drawn_with(cx, "ql-folder-row-0", Modifiers::none());
    click_drawn_with(cx, "ql-folder-row-2", ctrl());
    right_click(cx, "ql-folder-row-2");
    assert_eq!(look_names(&view, cx), ["00.txt", "02.txt"]);
    let paths = [
        PathBuf::from(r"C:\q\sub\00.txt"),
        PathBuf::from(r"C:\q\sub\02.txt"),
    ];
    wait_shell_in(
        cx,
        "Windows menu requested for the preview selection",
        || !shell.system_menus.lock().is_empty(),
    );
    assert_eq!(*shell.system_menus.lock(), [paths.to_vec()]);
    assert_eq!(
        screen::Screen::read(cx)
            .focused()
            .expect("menu focus")
            .role(),
        "Menu"
    );
    let mut menu_cx = VisualTestContext::from_window(menu_window(cx), &cx.cx);
    click_drawn(&mut menu_cx, "menu-command-Copy");
    wait_shell_in(cx, "preview files copied from the menu", || {
        shell.clipboard.lock().is_some()
    });
    let clipboard = shell.clipboard.lock().clone().expect("file clipboard").0;
    assert!(!clipboard.cut);
    assert_eq!(clipboard.paths, paths);
    assert_eq!(view.update(cx, |v, _| selected_names(v)), ["sub"]);

    right_click(cx, "ql-folder-row-1");
    assert_eq!(look_names(&view, cx), ["01.txt"]);
    cx.simulate_keystrokes("escape");
    assert!(menu_labels(&view, cx).is_none());
    assert!(view.update(cx, |v, _| v.quick_look.open));

    cx.simulate_keystrokes("shift-f10");
    cx.run_until_parked();
    let mut menu_cx = VisualTestContext::from_window(menu_window(cx), &cx.cx);
    click_drawn(&mut menu_cx, "menu-command-Delete");
    wait_until(cx, &view, "preview child recycled from the menu", |_| {
        !shell.ops().is_empty()
    });
    assert_eq!(
        shell.ops(),
        [FileOp::Delete {
            paths: vec![PathBuf::from(r"C:\q\sub\01.txt")],
            recycle: true,
        }]
    );
}

#[gpui::test]
fn quick_look_folder_marquee_crosses_rows_and_can_add_to_the_selection(cx: &mut TestAppContext) {
    let (view, cx) = folder_preview(cx, Arc::new(FakeShell::default()), 40);
    let row = |cx: &mut VisualTestContext, id| cx.debug_bounds(id).expect("row").center();
    let left = cx.debug_bounds("ql-folder").expect("list").left() + px(2.);
    let down = |cx: &mut VisualTestContext, at, modifiers| {
        cx.simulate_mouse_down(at, MouseButton::Left, modifiers);
        cx.run_until_parked();
    };
    let drag = |cx: &mut VisualTestContext, to, modifiers| {
        cx.simulate_mouse_move(to, Some(MouseButton::Left), modifiers);
        cx.run_until_parked();
    };
    let from = point(left, row(cx, "ql-folder-row-1").y);
    let to = row(cx, "ql-folder-row-3");
    down(cx, from, Modifiers::none());
    drag(cx, to, Modifiers::none());
    assert_eq!(look_names(&view, cx), ["01.txt", "02.txt", "03.txt"]);
    let to = row(cx, "ql-folder-row-2");
    drag(cx, to, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert_eq!(look_names(&view, cx), ["01.txt", "02.txt"]);

    let from = point(left, row(cx, "ql-folder-row-4").y);
    let to = row(cx, "ql-folder-row-3");
    down(cx, from, ctrl());
    drag(cx, to, ctrl());
    cx.simulate_mouse_up(to, MouseButton::Left, ctrl());
    assert_eq!(
        look_names(&view, cx),
        ["01.txt", "02.txt", "03.txt", "04.txt"]
    );
    cx.simulate_click(point(left, from.y), Modifiers::none());
    assert!(look_names(&view, cx).is_empty());

    let list = cx.debug_bounds("ql-folder").expect("list");
    let from = point(left, row(cx, "ql-folder-row-1").y);
    let to = point(list.center().x, list.bottom() + px(30.));
    down(cx, from, Modifiers::none());
    drag(cx, to, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    let offset = view.update(cx, |v, cx| {
        v.preview.read(cx).previewer.look_scroll.offset()
    });
    assert!(offset.y < px(0.), "dragging past the edge should scroll");
    let selected = look_names(&view, cx);
    assert_eq!(selected.first().map(String::as_str), Some("01.txt"));
    assert!(selected.len() > 5);
    assert_eq!(view.update(cx, |v, _| selected_names(v)), ["sub"]);
}

#[gpui::test]
fn quick_look_folder_delete_only_targets_selected_children(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = folder_preview(cx, Arc::clone(&shell), 2);
    cx.simulate_keystrokes("delete");
    assert!(view.update(cx, |v, _| v.quick_look.open));
    assert!(shell.ops().is_empty());

    click_drawn_with(cx, "ql-folder-row-1", Modifiers::none());
    cx.simulate_keystrokes("delete");
    wait_until(cx, &view, "preview child recycled", |_| {
        !shell.ops().is_empty()
    });
    assert_eq!(
        shell.ops(),
        [FileOp::Delete {
            paths: vec![PathBuf::from(r"C:\q\sub\01.txt")],
            recycle: true,
        }]
    );
}

/// The wheel over a text file scrolls it, and only it: the list behind stays put.
#[gpui::test]
fn wheel_scrolls_text_in_quick_look(cx: &mut TestAppContext) {
    let (view, cx) = long_text(cx);
    let list_before = view.update(cx, |v, _| v.list_scroll_for_test().y);
    wheel(cx, -5., Modifiers::none());
    let offset = view.update(cx, |v, cx| {
        v.preview.read(cx).previewer.look_scroll.offset().y
    });
    assert!(offset < px(0.), "the text should scroll, offset {offset:?}");
    assert_eq!(
        view.update(cx, |v, _| v.list_scroll_for_test().y),
        list_before,
        "the list scrolled behind Quick Look"
    );
}

/// Ctrl+wheel makes the text larger (it doesn't scroll it, and the list's icons stay as they
/// are); Ctrl+- and Ctrl+0 step back, and the zoom is dropped when Quick Look closes.
#[gpui::test]
fn ctrl_wheel_zooms_text_in_quick_look(cx: &mut TestAppContext) {
    let (view, cx) = long_text(cx);
    let tall = |cx: &mut VisualTestContext| {
        view.update(cx, |v, cx| {
            v.preview.read(cx).previewer.look_scroll.max_offset().y
        })
    };
    let before = tall(cx);
    let icons = view.update(cx, |v, _| v.icons.size);
    assert!((view.update(cx, |v, cx| v.preview.read(cx).doc_zoom()) - 1.).abs() < f32::EPSILON);

    wheel(cx, 3., ctrl());
    wheel(cx, 3., ctrl());
    let zoom = view.update(cx, |v, cx| v.preview.read(cx).doc_zoom());
    assert!(zoom > 1.2, "two notches in, zoom {zoom}");
    assert_eq!(
        view.update(cx, |v, cx| v
            .preview
            .read(cx)
            .previewer
            .look_scroll
            .offset()
            .y),
        px(0.)
    );
    assert!(tall(cx) > before, "larger text makes the page longer");
    assert_eq!(view.update(cx, |v, _| v.icons.size), icons);
    assert!(cx.debug_bounds("ql-doc-zoom").is_some(), "zoom chip shown");

    cx.simulate_keystrokes("ctrl--");
    assert!(view.update(cx, |v, cx| v.preview.read(cx).doc_zoom()) < zoom);
    cx.simulate_keystrokes("ctrl-0");
    assert!((view.update(cx, |v, cx| v.preview.read(cx).doc_zoom()) - 1.).abs() < f32::EPSILON);
    cx.run_until_parked();
    assert!(cx.debug_bounds("ql-doc-zoom").is_none(), "no chip at 100%");
    cx.simulate_keystrokes("ctrl-=");
    assert!(view.update(cx, |v, cx| v.preview.read(cx).doc_zoom()) > 1.);

    // Esc and Space still close it; reopened, it starts at 100%.
    cx.simulate_keystrokes("escape");
    assert!(!view.update(cx, |v, _| v.quick_look.open));
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    cx.simulate_keystrokes("space");
    assert!(view.update(cx, |v, _| v.quick_look.open));
    assert!((view.update(cx, |v, cx| v.preview.read(cx).doc_zoom()) - 1.).abs() < f32::EPSILON);
    cx.simulate_keystrokes("space");
    assert!(!view.update(cx, |v, _| v.quick_look.open));
}

/// Page and page count of the PDF on screen.
fn pdf_page(v: &Explorer, cx: &App) -> Option<u32> {
    match v.preview.read(cx).shown().map(|p| &p.body) {
        Some(PreviewBody::Pdf(view)) if view.render.pages == 5 => Some(view.page),
        _ => None,
    }
}

/// On a PDF the wheel turns pages; zoomed in, it first scrolls the page, then turns to the next
/// one at its top.
#[gpui::test]
fn wheel_turns_pdf_pages_after_scrolling_them(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\p", vec![file("a.pdf", 100)]);
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = setup(cx, fs, Arc::clone(&shell), r"C:\p");
    wait_until(cx, &view, "load", loaded(r"C:\p"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    cx.simulate_keystrokes("down space");
    wait_until_app(cx, &view, "page 0", |v, cx| pdf_page(v, cx) == Some(0));
    cx.run_until_parked();

    wheel(cx, -3., Modifiers::none());
    wait_until_app(cx, &view, "page 1", |v, cx| pdf_page(v, cx) == Some(1));
    wheel(cx, 3., Modifiers::none());
    wait_until_app(cx, &view, "back to page 0", |v, cx| {
        pdf_page(v, cx) == Some(0)
    });

    // Zoomed in, the page is taller than the stage and is rendered for the larger box.
    let fitted = shell
        .pdf_renders
        .lock()
        .last()
        .map(|r| r.2)
        .expect("rendered");
    wheel(cx, 3., ctrl());
    wheel(cx, 3., ctrl());
    wheel(cx, 3., ctrl());
    // The larger render runs in the background.
    let rendered_larger = || {
        shell
            .pdf_renders
            .lock()
            .last()
            .is_some_and(|r| r.2.1 > fitted.1)
    };
    wait_until(cx, &view, "zoomed page rendered larger", |_| {
        rendered_larger()
    });
    assert_eq!(view.update(cx, |v, cx| pdf_page(v, cx)), Some(0));
    assert!(
        view.update(cx, |v, cx| v
            .preview
            .read(cx)
            .previewer
            .look_scroll
            .max_offset()
            .y)
            > px(0.)
    );

    wheel(cx, -1., Modifiers::none());
    assert!(
        view.update(cx, |v, cx| v
            .preview
            .read(cx)
            .previewer
            .look_scroll
            .offset()
            .y)
            < px(0.),
        "the first notch scrolls the page"
    );
    assert_eq!(view.update(cx, |v, cx| pdf_page(v, cx)), Some(0));
    // Stop once the turn is asked for: the page renders in the background, and more notches
    // before it lands would scroll the new page.
    let turning_to = |v: &Explorer, cx: &App| match v.preview.read(cx).shown().map(|p| &p.body) {
        Some(PreviewBody::Pdf(view)) => Some(view.turning_to()),
        _ => None,
    };
    for _ in 0..60 {
        if view.update(cx, |v, cx| turning_to(v, cx)) == Some(1) {
            break;
        }
        wheel(cx, -3., Modifiers::none());
    }
    wait_until_app(cx, &view, "page 1 after scrolling", |v, cx| {
        pdf_page(v, cx) == Some(1)
    });
    assert_eq!(
        view.update(cx, |v, cx| v
            .preview
            .read(cx)
            .previewer
            .look_scroll
            .offset()
            .y),
        px(0.),
        "the next page starts at its top"
    );
}
