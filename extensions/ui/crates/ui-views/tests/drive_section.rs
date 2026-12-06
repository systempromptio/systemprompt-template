// The Drive drawn from its section: the list in each of its states, the
// open document in each kind, and every sheet, at every size; a press is an
// intent the section turns into a request of its host.

use systemprompt_ui_sections::drive::model::{
    Access, Comment, DocKind, DriveOpened, DriveScope, Entry, EntryKind, Listing, RenderedPage,
    Revision,
};
use systemprompt_ui_sections::drive::sharing::{Grant, Invite, PublicLink, Sharing};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveBody, DriveCapability, DriveIntent, DriveNotice, DriveNoticeTitle, DrivePort,
    DriveProblem, DriveRequest, DriveState, answer, dispatch,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::locale::parity::assert_parity;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, el};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::drive::section::{
    DRIVE_BODY_KEY, DRIVE_NOTICE_KEY, DRIVE_PAGE_FRAME_KEY, DRIVE_SECTION_KEY, DriveSlots,
    DriveWords, Over, drive_dialogs, drive_over, drive_section_page, entry_key,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, COMPACT, assert_state, assert_still, find, has, read, run, sizes, tokens,
};

struct App {
    state: DriveState,
    size: SizeClass,
    asked: Vec<DriveRequest>,
}

impl DrivePort for App {
    fn drive(&mut self) -> &mut DriveState {
        &mut self.state
    }

    fn request(&mut self, request: DriveRequest) {
        self.asked.push(request);
    }
}

fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn entry(id: &str, name: &str, kind: EntryKind) -> Entry {
    Entry {
        id: at(id),
        kind,
        name: name.to_owned(),
        owner: "Ada".to_owned(),
        modified: None,
        size: Some(2048),
        access: Access::Own,
    }
}

fn empty(size: SizeClass) -> App {
    let mut app = App {
        state: DriveState::default(),
        size,
        asked: Vec::new(),
    };
    dispatch(&mut app, DriveIntent::Show(DriveScope::Mine));
    app
}

fn listed(size: SizeClass) -> App {
    let mut app = empty(size);
    answer(
        &mut app,
        DriveAnswer::Listed {
            listing: Listing {
                entries: vec![
                    entry("plans", "Plans", EntryKind::Folder),
                    entry("notes", "Notes.md", EntryKind::Document(DocKind::Markdown)),
                    entry("brief", "Brief.docx", EntryKind::Document(DocKind::Word)),
                ],
                more: true,
            },
            extends: false,
        },
    );
    app.asked.clear();
    app
}

fn opened(size: SizeClass, kind: DocKind, body: DriveBody) -> App {
    let mut app = listed(size);
    dispatch(&mut app, DriveIntent::Open(at("notes")));
    answer(
        &mut app,
        DriveAnswer::Opened(Box::new(DriveOpened {
            id: at("notes"),
            name: "Notes.md".to_owned(),
            kind,
            access: Access::Own,
            path: Some("Plans / Notes.md".to_owned()),
            head: at("r2"),
        })),
    );
    answer(
        &mut app,
        DriveAnswer::Body {
            id: at("notes"),
            body,
        },
    );
    answer(
        &mut app,
        DriveAnswer::Comments {
            id: at("notes"),
            comments: vec![
                Comment {
                    id: at("c1"),
                    author: "Grace".to_owned(),
                    body: "Is the date right?".to_owned(),
                    at: None,
                    resolved: false,
                    reply: false,
                    anchor: None,
                    parent: None,
                },
                Comment {
                    id: at("c2"),
                    author: "Ada".to_owned(),
                    body: "Fixed.".to_owned(),
                    at: None,
                    resolved: true,
                    reply: true,
                    anchor: None,
                    parent: Some(at("c1")),
                },
            ],
        },
    );
    app.asked.clear();
    app
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let cx: (SizeClass, fn(&mut App, DriveIntent)) = (app.size, dispatch::<App>);
    let mut layer = Vec::new();
    let page = drive_section_page::<App>(t, &app.state, cx, DriveSlots::default());
    if !app.size.is_compact() {
        drive_dialogs::<App>(t, &app.state, cx, &mut layer);
        return root(page, layer);
    }
    // A phone presents what is open as a bottom sheet of its own; here the
    // sheet's content stands under the page.
    let over = match drive_over::<App>(t, &app.state, cx) {
        Some(Over::Sheet(sheet)) => sheet.children,
        Some(Over::Confirm(ask)) => vec![el().key(format!("{}-confirm", ask.key)).label(ask.body)],
        None => Vec::new(),
    };
    root(col().w_full().child(page).children(over), layer)
}

fn drawn(app: &App, key: &str) {
    for (size, window) in sizes() {
        let app = App {
            state: app.state.clone(),
            size,
            asked: Vec::new(),
        };
        let rt = run(app, view, window, false);
        assert_still(&rt);
        assert_state(&rt, size);
        assert!(has(&rt, key), "{key} at {size:?}");
    }
}

#[test]
fn every_word_is_written_in_every_language() {
    assert_parity::<DriveWords>();
}

#[test]
fn the_list_draws_loading_rows_empty_and_failed_at_every_size() {
    drawn(&empty(SizeClass::Compact), "drive-loading");
    drawn(&listed(SizeClass::Compact), &entry_key("notes"));
    let mut none = empty(SizeClass::Compact);
    answer(
        &mut none,
        DriveAnswer::Listed {
            listing: Listing::default(),
            extends: false,
        },
    );
    drawn(&none, "drive-empty");
    let mut failed = empty(SizeClass::Compact);
    failed.state.failed = Some(DriveProblem::Unreachable);
    drawn(&failed, "drive-failed");
}

#[test]
fn a_row_says_its_kind_and_size_and_opens_its_menu() {
    let mut rt = run(listed(SizeClass::Compact), view, COMPACT, false);
    let row = find(&rt, &entry_key("notes")).label.unwrap_or_default();
    assert!(row.contains("Notes.md"), "{row}");
    assert!(row.contains("Markdown"), "{row}");
    assert!(row.contains("2 KB"), "{row}");
    assert!(has(&rt, DRIVE_SECTION_KEY));
    assert!(has(&rt, "drive-menu-notes"));
    rt.update(|app, _| dispatch(app, DriveIntent::ToggleMenu(at("notes"))));
    rt.frame(0.0);
    for key in [
        "drive-menu-open",
        "drive-menu-rename",
        "drive-menu-move",
        "drive-menu-copy",
        "drive-menu-share",
        "drive-menu-select",
        "drive-menu-trash",
    ] {
        assert!(has(&rt, key), "{key}");
    }
}

#[test]
fn inside_a_folder_compact_has_one_way_back_and_wider_has_the_path() {
    let mut app = listed(SizeClass::Compact);
    dispatch(&mut app, DriveIntent::Open(at("plans")));
    let state = app.state.clone();
    let rt = run(app, view, COMPACT, false);
    assert!(has(&rt, "drive-up"));
    assert!(has(&rt, "drive-folder-name"));
    assert!(!has(&rt, "drive-crumb-top"));
    let wide = App {
        state,
        size: SizeClass::Regular,
        asked: Vec::new(),
    };
    let rt = run(wide, view, (1280.0, 800.0), false);
    assert!(has(&rt, "drive-crumb-top"));
    assert!(has(&rt, "drive-crumb-plans"));
}

#[test]
fn every_sheet_draws_at_every_size() {
    let sheets = [
        (DriveIntent::AskCreate, "drive-new-folder"),
        (DriveIntent::AskSort, "drive-sort-name"),
        (DriveIntent::AskNewFolder, "drive-name-field"),
        (DriveIntent::AskRename(at("notes")), "drive-name-save"),
        (DriveIntent::AskMove(at("notes")), "drive-picker-confirm"),
        (DriveIntent::AskTrash(at("notes")), "drive-trash-confirm"),
    ];
    for (intent, key) in sheets {
        let mut app = listed(SizeClass::Compact);
        dispatch(&mut app, intent);
        drawn(&app, key);
    }
}

#[test]
fn trashing_is_asked_as_a_destructive_confirmation() {
    let mut app = listed(SizeClass::Compact);
    dispatch(&mut app, DriveIntent::AskTrash(at("plans")));
    let t = tokens(BRAND, false);
    let cx: (SizeClass, fn(&mut App, DriveIntent)) = (app.size, dispatch::<App>);
    let Some(Over::Confirm(ask)) = drive_over::<App>(t, &app.state, cx) else {
        panic!("a trash is a confirmation");
    };
    assert!(ask.destructive);
    assert!(ask.body.contains("Plans"), "{}", ask.body);
    assert_eq!(ask.yes, DriveIntent::ConfirmTrash);
}

#[test]
fn a_document_reads_as_its_kind_at_every_size() {
    let page = DriveBody::Page(RenderedPage {
        html: "<p>Brief</p>".to_owned(),
        policy: Some("default-src 'none'".to_owned()),
    });
    let bodies = [
        (
            DocKind::Markdown,
            DriveBody::Loading,
            "drive-document-lines",
        ),
        (
            DocKind::Markdown,
            DriveBody::Markdown("# Notes\n\nA line.".to_owned()),
            "drive-document-markdown",
        ),
        (
            DocKind::Text,
            DriveBody::Text("plain".to_owned()),
            "drive-document-text",
        ),
        (DocKind::Word, page, DRIVE_PAGE_FRAME_KEY),
        (DocKind::Other, DriveBody::Unreadable, "drive-document-none"),
        (
            DocKind::Markdown,
            DriveBody::Markdown(String::new()),
            "drive-document-empty",
        ),
        (
            DocKind::Markdown,
            DriveBody::Failed(DriveProblem::Unreachable),
            "drive-document-failed",
        ),
    ];
    for (kind, body, key) in bodies {
        let app = opened(SizeClass::Compact, kind, body);
        assert!(app.state.reader.is_some());
        drawn(&app, key);
    }
    let rt = run(
        opened(
            SizeClass::Compact,
            DocKind::Text,
            DriveBody::Text("x".to_owned()),
        ),
        view,
        COMPACT,
        false,
    );
    assert!(has(&rt, DRIVE_BODY_KEY));
    let comments = find(&rt, "drive-comments").label.unwrap_or_default();
    assert!(
        comments.contains('1'),
        "open comments are counted: {comments}"
    );
}

fn with_revisions() -> App {
    let mut revisions = opened(
        SizeClass::Compact,
        DocKind::Text,
        DriveBody::Text("x".to_owned()),
    );
    dispatch(&mut revisions, DriveIntent::ShowRevisions);
    answer(
        &mut revisions,
        DriveAnswer::Revisions {
            id: at("notes"),
            revisions: vec![
                Revision {
                    id: at("r2"),
                    author: "Ada".to_owned(),
                    message: Some("Tidied".to_owned()),
                    at: None,
                    by_agent: false,
                },
                Revision {
                    id: at("r1"),
                    author: "Scribe".to_owned(),
                    message: None,
                    at: None,
                    by_agent: true,
                },
            ],
        },
    );
    revisions
}

#[test]
fn comments_revisions_and_sharing_are_sheets_over_the_document() {
    let mut comments = opened(
        SizeClass::Compact,
        DocKind::Text,
        DriveBody::Text("x".to_owned()),
    );
    dispatch(&mut comments, DriveIntent::ShowComments);
    drawn(&comments, "drive-comment-field");

    drawn(&with_revisions(), "drive-revision-restore-r1");

    let mut share = opened(
        SizeClass::Compact,
        DocKind::Text,
        DriveBody::Text("x".to_owned()),
    );
    dispatch(&mut share, DriveIntent::AskShare(at("notes")));
    answer(
        &mut share,
        DriveAnswer::Access {
            id: at("notes"),
            sharing: Box::new(Sharing {
                owner: "Ada".to_owned(),
                grants: vec![Grant {
                    id: at("g1"),
                    user: Some(at("u-grace")),
                    name: "Grace".to_owned(),
                    level: Access::Edit,
                    inherited_from: None,
                }],
                links: vec![PublicLink {
                    id: at("l1"),
                    expires: None,
                    opened: 3,
                    protected: false,
                }],
                invites: vec![Invite {
                    id: at("i1"),
                    email: "new@example.com".to_owned(),
                    level: Access::View,
                    claimed: false,
                }],
            }),
        },
    );
    let state = share.state.clone();
    drawn(&share, "drive-grant-g1");
    let app = App {
        state,
        size: SizeClass::Compact,
        asked: Vec::new(),
    };
    let rt = run(app, view, COMPACT, false);
    for key in [
        "drive-owner",
        "drive-invite-i1",
        "drive-link-l1",
        "drive-link-create",
    ] {
        assert!(has(&rt, key), "{key}");
    }
}

#[test]
fn a_refusal_is_said_above_the_rows_in_the_page_language() {
    let mut app = listed(SizeClass::Compact);
    app.state.locale = Locale::Nl;
    app.state.notice = Some(DriveNotice {
        title: DriveNoticeTitle::Uploaded,
        problem: DriveProblem::Withheld {
            capability: DriveCapability::Upload,
        },
    });
    let mut rt = run(app, view, COMPACT, false);
    assert_still(&rt);
    assert!(has(&rt, DRIVE_NOTICE_KEY));
    let new = find(&rt, "drive-new").label.unwrap_or_default();
    assert_eq!(new, "Nieuw");
    rt.update(|app, _| dispatch(app, DriveIntent::DismissNotice));
    rt.frame(0.0);
    assert!(read(&mut rt, |app| app.state.notice.is_none()));
}
