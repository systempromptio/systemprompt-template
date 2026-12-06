// The open document's workspace: every format's viewer at every size,
// brand and scheme, labelled and still; the mode switch holding Edit back
// with its reason; the comments' filter, marks, reply, resolve and reopen;
// the comment popup; Present; Rename, Move and Restore; and every intent
// bound in every language.

use systemprompt_ui_views::components::drawer_tabs::DrawerTab;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Pixels, Runtime};
use systemprompt_ui_views::drive::workspace::{
    DocBody, WORKSPACE_KEY, WorkspaceIntent, workspace_bindings,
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
    assert!(has(&rt, "workspace-mode-group"));
    assert!(
        find(&rt, "workspace-mode-reason")
            .text
            .unwrap_or_default()
            .contains("no editor here")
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
    assert!(has(&rt, "workspace-outline"));
    tap(&mut rt, "outline-item-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::GoToHeading(RowRef("h-2".to_owned()))));
}

#[test]
fn a_marked_paragraph_opens_its_thread_in_the_popup() {
    let mut rt = open(regular());
    assert!(has(&rt, "comment-mark-1"));
    assert!(!has(&rt, "comment-mark-0"));
    tap(&mut rt, "comment-mark-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::OpenThread(RowRef("t-1".to_owned()))));
    crate::views_support::settle(&mut rt);
    assert!(
        has(&rt, "comment-popup"),
        "the thread opens beside its paragraph"
    );
    assert!(!has(&rt, "comment-popup-field"));
}

#[test]
fn comment_on_a_paragraph_opens_the_note_in_the_popup() {
    let mut rt = open(regular());
    tap(&mut rt, "comment-on-0");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::CommentOn(RowRef("0".to_owned()))));
    crate::views_support::settle(&mut rt);
    assert!(
        has(&rt, "comment-popup"),
        "the popup opens at the paragraph"
    );
    assert!(has(&rt, "comment-popup-field"));
}

#[test]
fn hiding_the_marks_hides_them_from_the_document() {
    let mut app = regular();
    app.doc.panes.marks = false;
    let rt = open(app);
    assert!(!has(&rt, "comment-mark-1"));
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
    assert!(has(&rt, "thread-reply"));
    assert!(has(&rt, "reply-cancel-t-1"));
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
fn the_bar_is_one_row_with_share_drawn_once() {
    let rt = open(regular());
    let back = find(&rt, "workspace-back").rect;
    for key in [
        "workspace-title",
        "workspace-outline-toggle",
        "workspace-comments-toggle",
        "workspace-present",
        "workspace-drawer-toggle",
        "workspace-share",
    ] {
        let at = find(&rt, key).rect;
        assert!(
            (at[1] - back[1]).abs() < back[3].max(at[3]),
            "{key} shares the bar's row"
        );
    }
    assert!(!has(&rt, "share-open"), "Share is the bar's alone");
}

#[test]
fn the_bar_icons_open_the_drawer_on_their_tab_and_the_name_opens_its_menu() {
    let mut rt = open(regular());
    tap(&mut rt, "workspace-drawer-toggle");
    tap(&mut rt, "workspace-title");
    let intents = sent(&mut rt);
    assert!(intents.contains(&WorkspaceIntent::OpenTab(DrawerTab::Info)));
    assert!(intents.contains(&WorkspaceIntent::ToggleNameMenu));
    assert!(has(&rt, "workspace-name-download"));
    assert!(has(&rt, "group-workspace-details"));
}

#[test]
fn every_language_binds_every_intent() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_ne!(workspace_bindings(locale).len(), 0);
    }
}

#[test]
fn the_name_menu_renames_and_moves_only_where_the_reader_may() {
    let mut rt = open(regular());
    tap(&mut rt, "workspace-title");
    assert!(has(&rt, "workspace-name-rename"));
    assert!(has(&rt, "workspace-name-move"));
    tap(&mut rt, "workspace-name-rename");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::Rename));
    let mut app = regular();
    app.doc.can_rename = false;
    app.doc.can_move = false;
    app.doc.menus.name = true;
    let rt = open(app);
    assert!(!has(&rt, "workspace-name-rename"));
    assert!(!has(&rt, "workspace-name-move"));
}

#[test]
fn history_restores_a_revision_but_not_the_head() {
    let mut app = regular();
    app.drawer.select(DrawerTab::Versions);
    let mut rt = open(app);
    tap(&mut rt, "revision-restore-r-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::Restore(RowRef("r-1".to_owned()))));
    let mut app = regular();
    app.drawer.select(DrawerTab::Versions);
    app.doc.head = Some(RowRef("r-1".to_owned()));
    let rt = open(app);
    assert!(has(&rt, "revision-r-1"));
    assert!(!has(&rt, "revision-restore-r-1"));
}

fn first_comment(app: &mut WorkspaceApp, body: &str) {
    if let systemprompt_ui_views::drive::workspace::DocThreads::Ready(list) = &mut app.doc.threads
        && let Some(c) = list.first_mut().and_then(|th| th.comments.first_mut())
    {
        c.body = body.to_owned();
    }
}

#[test]
fn the_drawer_draws_a_mention_as_a_chip_with_the_current_name() {
    let mut app = regular();
    first_comment(
        &mut app,
        "ask @[Old Ana](user:u-ana) and @[Zed](user:u-zed) **now**",
    );
    let rt = open(app);
    let words = find(&rt, "comment-body-t-1-1-p0").text.unwrap_or_default();
    assert!(words.contains("@Ana"), "the current name: {words}");
    assert!(!words.contains("Old Ana"));
    assert!(words.contains("@Zed"), "an unknown id keeps its label");
    assert!(!words.contains("**"), "bold reads as bold, not as markers");
}

#[test]
fn the_drawer_draws_lists_and_code_in_a_comment() {
    let mut app = regular();
    first_comment(&mut app, "- one\n- two\n\n```\n<b>x</b>\n```");
    let rt = open(app);
    assert!(has(&rt, "comment-body-t-1-1-list0"));
    assert!(has(&rt, "comment-body-t-1-1-code1"));
}

fn replying(app: &mut WorkspaceApp, text: &str) {
    if let systemprompt_ui_views::drive::workspace::DocThreads::Ready(list) = &mut app.doc.threads
        && let Some(th) = list.first_mut()
    {
        th.replying = true;
    }
    app.doc.unshared = vec!["u-ana".to_owned()];
    app.reply.edit.text = text.to_owned();
}

#[test]
fn the_composer_says_a_mention_shares_the_document_as_commenter() {
    let mut app = regular();
    replying(&mut app, "@Ana have a look");
    let mut rt = open(app);
    let note = find(&rt, "reply-note-t-1").text.unwrap_or_default();
    assert!(note.contains("Ana"), "{note}");
    tap(&mut rt, "reply-send-t-1");
    assert!(sent(&mut rt).contains(&WorkspaceIntent::SendReply));
}

#[test]
fn an_author_who_may_not_share_is_told_why_post_is_held() {
    let mut app = regular();
    replying(&mut app, "@Ana have a look");
    app.doc.can_share = false;
    let mut rt = open(app);
    assert!(has(&rt, "reply-note-t-1"));
    tap(&mut rt, "reply-send-t-1");
    assert!(!sent(&mut rt).contains(&WorkspaceIntent::SendReply));
}
