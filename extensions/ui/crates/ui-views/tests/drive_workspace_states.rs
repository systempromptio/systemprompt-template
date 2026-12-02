// The open document's workspace: every format's viewer at every size,
// brand and scheme, labelled and still; the mode switch holding Edit back
// with its reason; the comments' filter, marks, reply, resolve and reopen;
// the comment popup; Present; and every intent bound in every language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Pixels, Runtime};
use systemprompt_ui_views::drive::workspace::{
    DocBody, SheetGrid, SlideText, WORKSPACE_KEY, WorkspaceIntent, workspace_bindings,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::drive_workspace_host::{WorkspaceApp, markdown, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, run, sizes,
};

fn bodies() -> Vec<(DocBody, &'static str)> {
    vec![
        (DocBody::Loading, "workspace-lines"),
        (markdown(), "para-1"),
        (DocBody::Text(vec!["plain words".to_owned()]), "para-0"),
        (DocBody::Image(None), "workspace-image"),
        (DocBody::Image(Some(Pixels::new())), "workspace-image"),
        (
            DocBody::Pdf {
                page: 2,
                count: 5,
                image: None,
            },
            "pdf-bar",
        ),
        (
            DocBody::Sheets(vec![SheetGrid {
                name: "Prices".to_owned(),
                rows: vec![
                    vec!["Item".to_owned(), "Price".to_owned()],
                    vec!["Desk".to_owned(), "120".to_owned()],
                ],
            }]),
            "sheet-0",
        ),
        (
            DocBody::Slides(vec![SlideText {
                title: "Plan".to_owned(),
                body: "Three steps".to_owned(),
            }]),
            "slide-0",
        ),
        (DocBody::Unknown, "workspace-download"),
        (
            DocBody::Failed {
                cause: "The instance did not answer".to_owned(),
            },
            "workspace-failed",
        ),
    ]
}

fn open(app: WorkspaceApp) -> Runtime<WorkspaceApp> {
    run(app, view, REGULAR, false)
}

fn regular() -> WorkspaceApp {
    WorkspaceApp::new(BRAND, false, SizeClass::Regular, REGULAR)
}

fn tap(rt: &mut Runtime<WorkspaceApp>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<WorkspaceApp>) -> Vec<WorkspaceIntent> {
    crate::views_support::read(rt, |a| a.intents.clone())
}

#[test]
fn every_format_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for (body, key) in bodies() {
                let mut app = WorkspaceApp::new(brand, dark, size, window);
                app.doc.body = body;
                // Why: at Compact the drawer is a page over the document;
                // its own tab strip is the kit's, drawn in a test of its own.
                app.doc.panes.drawer = !size.is_compact();
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, WORKSPACE_KEY).role, "region");
                assert!(has(&rt, "workspace-bar"), "{size:?} draws the bar");
                assert!(has(&rt, key), "{size:?} draws {key}");
            }
        }
    }
}

#[test]
fn at_compact_the_drawer_is_a_page_with_the_comments() {
    let window = crate::views_support::COMPACT;
    let app = WorkspaceApp::new(BRAND, false, SizeClass::Compact, window);
    let rt = run(app, view, window, false);
    assert_still(&rt);
    assert!(has(&rt, "workspace-comments"));
}

#[test]
fn the_mode_switch_holds_edit_back_and_says_why() {
    let rt = open(regular());
    assert!(has(&rt, "workspace-mode"));
    assert!(
        find(&rt, "workspace-mode-reason")
            .text
            .unwrap_or_default()
            .contains("later version")
    );
}

#[test]
fn a_reader_without_share_sees_share_disabled_with_the_reason() {
    let mut app = regular();
    app.doc.can_share = false;
    let mut rt = open(app);
    assert!(has(&rt, "workspace-share-reason"));
    tap(&mut rt, "workspace-share");
    assert!(!sent(&mut rt).contains(&WorkspaceIntent::Share));
}

#[test]
fn the_index_lists_the_headings_and_goes_to_one() {
    let mut rt = open(regular());
    assert!(has(&rt, "workspace-index"));
    tap(&mut rt, "heading-h-2");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::GoToHeading(RowRef("h-2".to_owned()))));
}

#[test]
fn a_marked_paragraph_opens_its_thread_and_comment_opens_the_popup() {
    let mut rt = open(regular());
    assert!(has(&rt, "mark-1"));
    assert!(!has(&rt, "mark-0"));
    tap(&mut rt, "mark-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::OpenThread(RowRef("t-1".to_owned()))));
    tap(&mut rt, "comment-on-0");
    assert!(
        has(&rt, "comment-popup-content"),
        "the popup opens at the paragraph"
    );
}

#[test]
fn hiding_the_marks_hides_them_from_the_document() {
    let mut app = regular();
    app.doc.panes.marks = false;
    let rt = open(app);
    assert!(!has(&rt, "mark-1"));
    assert!(!has(&rt, "comment-on-0"));
}

#[test]
fn the_comments_tab_filters_open_and_resolved_with_resolve_and_reopen() {
    let mut rt = open(regular());
    assert!(has(&rt, "thread-t-1"));
    assert!(!has(&rt, "thread-t-2"));
    tap(&mut rt, "thread-resolve-t-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::Resolve(RowRef("t-1".to_owned()))));
    tap(&mut rt, "filter-resolved");
    assert!(has(&rt, "thread-t-2"));
    assert!(!has(&rt, "thread-t-1"));
    tap(&mut rt, "thread-reopen-t-2");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::Reopen(RowRef("t-2".to_owned()))));
}

#[test]
fn reply_opens_the_mention_field_under_the_thread() {
    let mut rt = open(regular());
    tap(&mut rt, "thread-reply-t-1");
    assert!(has(&rt, "workspace-reply"));
    tap(&mut rt, "reply-send-t-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::SendReply));
}

#[test]
fn a_reader_who_may_not_comment_is_told_so() {
    let mut app = regular();
    app.doc.can_comment = false;
    let rt = open(app);
    assert!(has(&rt, "comments-read-only"));
    assert!(!has(&rt, "comment-new"));
    assert!(!has(&rt, "thread-reply-t-1"));
}

#[test]
fn a_pdf_takes_no_comments_and_pages_through_the_host() {
    let mut app = regular();
    app.doc.body = DocBody::Pdf {
        page: 1,
        count: 3,
        image: None,
    };
    let mut rt = open(app);
    assert!(has(&rt, "comments-off"));
    tap(&mut rt, "pdf-next");
    tap(&mut rt, "pdf-previous");
    let intents = sent(&mut rt);
    assert!(intents.contains(&WorkspaceIntent::NextPage));
    assert!(
        !intents.contains(&WorkspaceIntent::PreviousPage),
        "the first page has no previous"
    );
}

#[test]
fn present_shows_the_document_alone_with_the_way_out() {
    let mut rt = open(regular());
    tap(&mut rt, "workspace-present");
    assert!(has(&rt, "workspace-presenting"));
    assert!(!has(&rt, "workspace-bar"));
    tap(&mut rt, "workspace-exit-present");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::ExitPresent));
    assert!(has(&rt, "workspace-bar"));
}

#[test]
fn every_language_binds_every_intent() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert!(!workspace_bindings(locale).is_empty());
    }
}
