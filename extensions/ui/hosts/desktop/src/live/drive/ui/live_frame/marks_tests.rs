//! The open live page's comments in its pane: the marker run once the page
//! has loaded with the open threads by their node's place and again when
//! they or the marks toggle change, a pick opening the comment popup at its
//! node where it sits in the window, a press or Escape in the page counting
//! as one outside the popup, a mark opening its thread, the marks report kept
//! for marked threads alone, and the index going to a heading in the pane.

use systemprompt_identifiers::{DocumentId, UserId};
use systemprompt_models::documents::live_pages::{LivePagePermissions, LivePageViewer};
use systemprompt_ui_screens::build::drive::AnchorChoice;
use systemprompt_ui_sections::drive::Reader;
use systemprompt_ui_sections::drive::model::{Access, Comment, DriveOpened};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::super::LiveApp;
use super::super::super::super::tests::signed_in;
use super::marks::{heard, threads};
use super::pane::serve_with;
use crate::live::destinations::drive::OpenDocument;
use crate::platform::webview::driver::{PaneEvent, PaneHost};
use crate::platform::webview::fake::{DriverCall, RecordingDriver};
use crate::platform::webview::report::{Mark, PickRect, Report};
use crate::platform::webview::slot::LiveSlot;

const VIEWER: &str = "user-me";

fn comment(id: &str, node: &str, resolved: bool) -> Comment {
    Comment {
        id: RowRef(id.to_owned()),
        author: "Ada".to_owned(),
        body: "Check this".to_owned(),
        at: None,
        resolved,
        reply: false,
        anchor: Some(node.to_owned()),
        parent: None,
    }
}

fn permissions() -> LivePagePermissions {
    LivePagePermissions {
        capabilities: None,
        contract_version: None,
        revision: None,
        writer: false,
        viewer: LivePageViewer {
            id: UserId::new(VIEWER),
            name: "Me".to_owned(),
            email: None,
            owner: false,
        },
        states: std::collections::BTreeMap::new(),
        servers: Vec::new(),
    }
}

pub(super) fn app() -> LiveApp {
    let mut app = signed_in();
    app.drive.session.anchors = vec![
        AnchorChoice {
            node: "n1".to_owned(),
            excerpt: "Pipeline".to_owned(),
        },
        AnchorChoice {
            node: "n2".to_owned(),
            excerpt: "Acme renewal is due in March".to_owned(),
        },
    ];
    app.drive.section.reader = Some(Reader {
        opened: Some(DriveOpened {
            id: RowRef("doc-live".to_owned()),
            name: "Pipeline".to_owned(),
            kind: Default::default(),
            access: Access::Comment,
            path: None,
            head: RowRef("rev-1".to_owned()),
        }),
        comments: Some(vec![
            comment("t-open", "n2", false),
            comment("t-done", "n1", true),
        ]),
        ..Reader::default()
    });
    let d = &mut app.drive.ui.live;
    d.document = Some(DocumentId::new("doc-live"));
    d.source = Some("<h1>Pipeline</h1><p>Acme renewal is due in March</p>".to_owned());
    d.permissions = Some(permissions());
    d.place = Some([100.0, 50.0, 800.0, 600.0]);
    app.drive.open = Some(OpenDocument {
        id: DocumentId::new("doc-live"),
        name: "Pipeline".to_owned(),
        read: None,
    });
    app.drive.ui.live_slot = LiveSlot::new(true);
    app.drive.ui.workspace.panes.marks = true;
    app
}

pub(super) fn runs(host: &PaneHost<RecordingDriver>) -> Vec<String> {
    host.driver()
        .calls
        .iter()
        .filter_map(|c| match c {
            DriverCall::Run { script, .. } => Some(script.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn loaded(app: &mut LiveApp, host: &mut PaneHost<RecordingDriver>) {
    serve_with(app, host);
    host.driver_mut().queued.push(PaneEvent::Loaded {
        pane: 1,
        document: 1,
    });
    serve_with(app, host);
}

fn rect() -> PickRect {
    PickRect {
        left: 10,
        top: 20,
        width: 100,
        height: 18,
    }
}

fn pick(block: i64, quote: Option<&str>) -> Report {
    Report::Pick {
        block,
        quote: quote.map(str::to_owned),
        rect: rect(),
    }
}

#[test]
fn only_open_anchored_threads_are_marked_by_their_nodes_place() {
    let app = app();
    let marked: Vec<(String, usize)> = threads(&app).into_iter().map(|t| (t.id, t.block)).collect();
    assert_eq!(marked, [("t-open".to_owned(), 1)]);
}

#[test]
fn the_marker_runs_once_loaded_and_again_when_the_threads_or_the_toggle_change() {
    let mut app = app();
    let mut host = PaneHost::new(RecordingDriver::default());
    serve_with(&mut app, &mut host);
    assert!(
        runs(&host).iter().all(|s| !s.contains("const threads")),
        "nothing before the load"
    );
    loaded(&mut app, &mut host);
    let marking: Vec<String> = runs(&host)
        .into_iter()
        .filter(|s| s.contains("const threads"))
        .collect();
    assert_eq!(marking.len(), 1);
    assert!(marking[0].contains(r#""id":"t-open","block":1"#));
    assert!(marking[0].contains(r#"const nodes = ["Pipeline","Acme renewal is due in March"];"#));
    assert!(marking[0].contains("const shown = true;"));
    serve_with(&mut app, &mut host);
    assert_eq!(
        runs(&host)
            .iter()
            .filter(|s| s.contains("const threads"))
            .count(),
        1
    );
    assert_eq!(app.drive.ui.live.marked, ["t-open".to_owned()]);
    app.drive.ui.workspace.panes.marks = false;
    serve_with(&mut app, &mut host);
    let last = runs(&host)
        .into_iter()
        .rfind(|s| s.contains("const threads"))
        .unwrap_or_default();
    assert!(last.contains("const shown = false;") && last.contains("const threads = [];"));
    assert!(app.drive.ui.live.marked.is_empty());
}

#[test]
fn a_pick_opens_the_comment_popup_at_its_node_where_it_sits_in_the_window() {
    let mut app = app();
    heard(&mut app, pick(1, Some("renewal  is")));
    let ui = &app.drive.ui.workspace;
    assert_eq!(ui.comment_on, Some(1));
    assert_eq!(ui.comment_node.as_deref(), Some("n2"));
    assert_eq!(ui.popup_thread, None);
    let at = ui.popup.spot().map(|a| (a.x, a.y, a.w, a.h));
    assert_eq!(at, Some((110.0, 70.0, 100.0, 18.0)));
}

#[test]
fn a_pick_opens_nothing_for_a_foreign_quote_an_unnumbered_block_hidden_marks_or_no_leave() {
    let mut app = app();
    heard(&mut app, pick(1, Some("written by the page's script")));
    heard(&mut app, pick(7, None));
    assert_eq!(app.drive.ui.workspace.comment_on, None);
    app.drive.ui.workspace.panes.marks = false;
    heard(&mut app, pick(1, None));
    assert_eq!(app.drive.ui.workspace.comment_on, None);
    app.drive.ui.workspace.panes.marks = true;
    if let Some(o) = app
        .drive
        .section
        .reader
        .as_mut()
        .and_then(|r| r.opened.as_mut())
    {
        o.access = Access::View;
    }
    heard(&mut app, pick(1, None));
    assert_eq!(app.drive.ui.workspace.comment_on, None);
}

#[test]
fn a_press_closes_an_empty_popup_and_leaves_a_written_one_and_escape_closes_it_anyway() {
    let mut app = app();
    heard(&mut app, pick(0, None));
    assert!(app.drive.ui.workspace.popup.spot().is_some());
    heard(&mut app, Report::Press {});
    assert!(app.drive.ui.workspace.popup.spot().is_none());
    heard(&mut app, pick(1, None));
    app.drive.ui.workspace.note = TextEdit::new("Worth a look".to_owned());
    heard(&mut app, pick(0, None));
    assert_eq!(
        app.drive.ui.workspace.comment_on,
        Some(1),
        "a written popup does not move"
    );
    heard(&mut app, Report::Press {});
    assert!(app.drive.ui.workspace.popup.spot().is_some());
    heard(&mut app, Report::Escape {});
    assert!(app.drive.ui.workspace.popup.spot().is_none());
}

#[test]
fn a_mark_opens_its_thread_and_the_marks_report_is_kept_for_marked_threads_alone() {
    let mut app = app();
    app.drive.ui.live.marked = vec!["t-open".to_owned()];
    heard(
        &mut app,
        Report::Mark {
            id: "t-foreign".to_owned(),
        },
    );
    assert_eq!(app.drive.ui.workspace.selected, None);
    heard(
        &mut app,
        Report::Mark {
            id: "t-open".to_owned(),
        },
    );
    assert_eq!(
        app.drive.ui.workspace.selected,
        Some(RowRef("t-open".to_owned()))
    );
    let items = vec![
        Mark {
            id: "t-open".to_owned(),
            top: 120,
        },
        Mark {
            id: "t-foreign".to_owned(),
            top: 40,
        },
    ];
    heard(&mut app, Report::Marks { items });
    assert_eq!(
        app.drive.ui.live.marks,
        [Mark {
            id: "t-open".to_owned(),
            top: 120
        }]
    );
}
