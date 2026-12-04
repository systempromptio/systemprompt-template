// The open document's outline and comment marks: the rail beside the page
// where the window has room, the same headings as a flyout from the bar's
// toggle where it has not, the heading being read marked; a mark per
// paragraph holding the threads the filter shows, current while one is
// selected; the comment popup inside the window at every width, holding a
// thread or the note for a new one; and the drawer's thread selecting itself.

use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Key, Runtime};
use systemprompt_ui_views::drive::workspace::{
    CommentFilter, CommentPopup, DocThreads, WorkspaceIntent, margin_marks, margin_threads,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::drive_workspace_host::{WorkspaceApp, apply, document, markdown, thread, view};
use crate::views_support::{
    BRAND, COMPACT, REGULAR, WIDE, find, has, press, read, run, settle, tokens,
};

const HEIGHT: f32 = 800.0;
const NARROW: (f32, f32) = (720.0, HEIGHT);
// Why: wide enough for the rail and the page, not for the drawer too.
const MIDDLE: (f32, f32) = (1100.0, HEIGHT);

fn app(window: (f32, f32)) -> WorkspaceApp {
    let mut app = WorkspaceApp::new(BRAND, false, SizeClass::Regular, window);
    app.doc.panes.drawer = false;
    app
}

fn open(app: WorkspaceApp, window: (f32, f32)) -> Runtime<WorkspaceApp> {
    let mut rt = run(app, view, window, false);
    settle(&mut rt);
    rt
}

fn tap(rt: &mut Runtime<WorkspaceApp>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<WorkspaceApp>) -> Vec<WorkspaceIntent> {
    read(rt, |a| a.intents.clone())
}

fn row(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

#[test]
fn a_wide_window_draws_the_rail_beside_the_page_with_the_heading_being_read() {
    let rt = open(app(WIDE), WIDE);
    let rail = find(&rt, "workspace-outline");
    assert_eq!(rail.role, "navigation");
    assert!(
        !has(&rt, "workspace-outline-title"),
        "no flyout beside a rail"
    );
    let page = find(&rt, "para-0").rect;
    assert!(
        rail.rect[0] + rail.rect[2] <= page[0] + 1.0,
        "the rail {:?} is left of the page {page:?}",
        rail.rect
    );
    let current = find(&rt, "outline-item-0");
    assert!(
        current.label.unwrap_or_default().contains("you are here"),
        "the heading being read says so"
    );
    let other = find(&rt, "outline-item-1");
    assert!(!other.label.unwrap_or_default().contains("you are here"));
}

#[test]
fn a_narrow_window_draws_no_outline_until_it_is_asked_for() {
    let rt = open(app(NARROW), NARROW);
    assert!(
        !has(&rt, "workspace-outline"),
        "nothing covers the page unasked"
    );
    let page = find(&rt, "para-0").rect;
    assert!(
        page[2] > NARROW.0 / 2.0,
        "the page keeps the width, {} of {}",
        page[2],
        NARROW.0
    );
}

#[test]
fn asked_for_in_a_narrow_window_the_outline_is_a_flyout_that_closes_on_a_choice() {
    let mut asked = app(NARROW);
    asked.doc.panes.over = true;
    let mut rt = open(asked, NARROW);
    let over = find(&rt, "workspace-outline");
    assert_eq!(over.role, "dialog", "the outline is a flyout");
    assert!(has(&rt, "workspace-outline-title"));
    assert!(
        over.rect[0] >= 0.0 && over.rect[0] + over.rect[2] <= NARROW.0,
        "the flyout {:?} is inside the window",
        over.rect
    );
    tap(&mut rt, "outline-item-1");
    let intents = sent(&mut rt);
    assert!(intents.contains(&WorkspaceIntent::GoToHeading(row("h-2"))));
    assert!(intents.contains(&WorkspaceIntent::CloseOutline));
    assert!(!read(&mut rt, |a| a.doc.panes.over));
}

#[test]
fn the_drawer_takes_the_rails_room_first_and_the_toggle_opens_the_flyout() {
    let beside = open(app(MIDDLE), MIDDLE);
    assert_eq!(find(&beside, "workspace-outline").role, "navigation");
    let mut with = WorkspaceApp::new(BRAND, false, SizeClass::Regular, MIDDLE);
    with.doc.panes.drawer = true;
    let mut rt = open(with, MIDDLE);
    assert!(
        !has(&rt, "workspace-outline"),
        "with the drawer open the rail gives way at this width"
    );
    tap(&mut rt, "workspace-outline-toggle");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::OpenOutline));
    settle(&mut rt);
    assert_eq!(find(&rt, "workspace-outline").role, "dialog");
    press(&mut rt, Key::Escape);
    assert!(
        sent(&mut rt).contains(&WorkspaceIntent::CloseOutline),
        "Escape puts the flyout away"
    );
}

#[test]
fn on_a_touch_size_a_mark_is_a_touch_target() {
    let mut doc = document(markdown());
    doc.threads = DocThreads::Ready(vec![thread("t-1", Some(1), false)]);
    let touch = margin_marks(tokens(BRAND, false), &doc, (SizeClass::Compact, apply));
    assert_eq!(touch.len(), 1);
    let mut phone = WorkspaceApp::new(BRAND, false, SizeClass::Compact, COMPACT);
    phone.doc.panes.drawer = false;
    let rt = open(phone, COMPACT);
    let mark = find(&rt, "comment-mark-1").rect;
    assert!(mark[3] + 0.5 >= 44.0, "the mark is {} tall", mark[3]);
}

#[test]
fn with_room_the_toggle_hides_and_shows_the_rail() {
    let mut rt = open(app(WIDE), WIDE);
    tap(&mut rt, "workspace-outline-toggle");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::ToggleOutline));
    settle(&mut rt);
    assert!(!has(&rt, "workspace-outline"));
    tap(&mut rt, "workspace-outline-toggle");
    settle(&mut rt);
    assert_eq!(find(&rt, "workspace-outline").role, "navigation");
}

#[test]
fn the_outline_put_away_or_with_no_heading_draws_nothing() {
    let mut off = app(WIDE);
    off.doc.panes.outline = false;
    assert!(!has(&open(off, WIDE), "workspace-outline"));
    let mut none = app(NARROW);
    none.doc.panes.over = true;
    none.doc.outline.clear();
    assert!(!has(&open(none, NARROW), "workspace-outline"));
}

#[test]
fn a_paragraphs_mark_counts_the_threads_the_filter_shows() {
    let mut doc = document(markdown());
    doc.threads = DocThreads::Ready(vec![
        thread("t-1", Some(1), false),
        thread("t-3", Some(1), false),
        thread("t-2", Some(0), true),
        thread("t-4", None, false),
    ]);
    let open: Vec<(usize, usize)> = margin_threads(&doc)
        .into_iter()
        .map(|(p, here)| (p, here.len()))
        .collect();
    assert_eq!(
        open,
        [(1, 2)],
        "a resolved thread has no mark while Open shows"
    );
    doc.filter = CommentFilter::Resolved;
    let all: Vec<(usize, usize)> = margin_threads(&doc)
        .into_iter()
        .map(|(p, here)| (p, here.len()))
        .collect();
    assert_eq!(all, [(0, 1), (1, 2)]);
    doc.panes.marks = false;
    assert_eq!(margin_threads(&doc).len(), 0);
}

#[test]
fn a_mark_is_current_while_one_of_its_threads_is_selected() {
    let mut doc = document(markdown());
    doc.threads = DocThreads::Ready(vec![
        thread("t-1", Some(1), false),
        thread("t-3", Some(1), false),
    ]);
    let marks = margin_marks(tokens(BRAND, false), &doc, (SizeClass::Regular, apply));
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].1.key(), "comment-mark-1");
    assert_eq!(marks[0].1.count(), 2);
    assert!(!marks[0].1.is_current());
    doc.selected = Some(row("t-3"));
    assert!(
        margin_marks(tokens(BRAND, false), &doc, (SizeClass::Regular, apply))[0]
            .1
            .is_current()
    );
}

#[test]
fn every_paragraph_has_the_margin_and_the_mark_is_in_it() {
    let rt = open(app(REGULAR), REGULAR);
    assert!(has(&rt, "comment-margin-0"));
    let margin = find(&rt, "comment-margin-1").rect;
    let mark = find(&rt, "comment-mark-1").rect;
    let words = find(&rt, "para-1").rect;
    assert!(
        mark[0] >= margin[0] - 1.0 && mark[0] + mark[2] <= margin[0] + margin[2] + 1.0,
        "the mark {mark:?} is in the margin {margin:?}"
    );
    assert!(
        margin[0] + margin[2] <= words[0] + words[2] + 1.0,
        "the margin {margin:?} is inside the paragraph's row {words:?}"
    );
}

fn inside(rt: &Runtime<WorkspaceApp>, key: &str, width: f32) {
    let r = find(rt, key).rect;
    assert!(
        r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= width && r[1] + r[3] <= HEIGHT,
        "{key} at {r:?} leaves a {width} by {HEIGHT} window"
    );
    assert!(r[2] > 0.0 && r[3] > 0.0, "{key} has a size");
}

#[test]
fn a_marks_thread_opens_in_the_popup_inside_the_window_at_every_width() {
    for width in [720.0, 900.0, 1200.0] {
        let mut app = app((width, HEIGHT));
        app.doc.popup = Some(CommentPopup {
            paragraph: 1,
            thread: Some(row("t-1")),
        });
        let rt = open(app, (width, HEIGHT));
        inside(&rt, "comment-popup", width);
        assert!(
            has(&rt, "thread-t-1"),
            "the popup holds the thread at {width}"
        );
        assert!(has(&rt, "thread-resolve-t-1"));
        assert!(!has(&rt, "comment-popup-field"));
    }
}

#[test]
fn a_new_comment_opens_its_note_in_the_popup_inside_the_window_at_every_width() {
    for width in [720.0, 900.0, 1200.0] {
        let mut app = app((width, HEIGHT));
        app.doc.popup = Some(CommentPopup {
            paragraph: 0,
            thread: None,
        });
        let rt = open(app, (width, HEIGHT));
        inside(&rt, "comment-popup", width);
        assert!(has(&rt, "comment-popup-field"));
        assert!(has(&rt, "comment-popup-send"));
    }
}

#[test]
fn the_popup_beside_a_wide_page_does_not_cover_its_paragraphs_words() {
    let mut app = app(WIDE);
    app.doc.popup = Some(CommentPopup {
        paragraph: 1,
        thread: Some(row("t-1")),
    });
    let rt = open(app, WIDE);
    let popup = find(&rt, "comment-popup").rect;
    let margin = find(&rt, "comment-margin-1").rect;
    assert!(
        popup[0] >= margin[0] + margin[2] - 1.0,
        "the popup {popup:?} opens right of the margin {margin:?}"
    );
}

#[test]
fn escape_in_the_note_closes_the_popup() {
    let mut rt = open(app(REGULAR), REGULAR);
    tap(&mut rt, "comment-on-0");
    settle(&mut rt);
    assert!(has(&rt, "comment-popup-field"));
    press(&mut rt, Key::Escape);
    assert!(sent(&mut rt).contains(&WorkspaceIntent::ClosePopup));
    settle(&mut rt);
    assert!(!has(&rt, "comment-popup"));
}

#[test]
fn a_reader_who_may_not_comment_is_told_so_in_the_popup() {
    let mut app = app(REGULAR);
    app.doc.can_comment = false;
    app.doc.popup = Some(CommentPopup {
        paragraph: 0,
        thread: None,
    });
    let rt = open(app, REGULAR);
    assert!(has(&rt, "comment-popup-note"));
    assert!(!has(&rt, "comment-popup-field"));
}

#[test]
fn the_drawers_thread_selects_itself_by_its_quote() {
    let mut with = WorkspaceApp::new(BRAND, false, SizeClass::Regular, WIDE);
    with.doc.panes.drawer = true;
    let mut rt = open(with, WIDE);
    tap(&mut rt, "thread-select-t-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::SelectThread(row("t-1"))));
    assert_eq!(read(&mut rt, |a| a.doc.selected.clone()), Some(row("t-1")));
}

#[test]
fn a_new_comment_from_the_drawer_goes_on_the_paragraph_of_the_heading_being_read() {
    let mut with = WorkspaceApp::new(BRAND, false, SizeClass::Regular, WIDE);
    with.doc.panes.drawer = true;
    with.doc.outline.remove(0);
    with.doc.reading = Some(0);
    let mut rt = open(with, WIDE);
    tap(&mut rt, "comment-new");
    assert!(
        sent(&mut rt).contains(&WorkspaceIntent::CommentOn(row("1"))),
        "the first heading listed stands at paragraph 1"
    );
}
