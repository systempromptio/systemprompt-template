// The open document's workspace test host: the document, the kit parts the
// host keeps (the drawer, the comment popup and its note, the reply field)
// and the intents a press sent. Filtering the comments and asking to
// comment change the state the way the host's would.

use systemprompt_ui_views::components::anchored_popover::{Access, Anchor, AnchoredState};
use systemprompt_ui_views::components::drawer_tabs::{DrawerTab, DrawerTabsHost, DrawerTabsState};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::mention_field::{MentionState, Person};
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::drive::workspace::{
    BarMenus, CommentFilter, DocBody, DocEditing, DocHeading, DocModeIntent, DocPanes,
    DocPresence, DocThread, DocThreads, ThreadAnchor, WorkspaceDocument, WorkspaceHost,
    WorkspaceIntent, WorkspaceParts, drive_workspace_centre, drive_workspace_editing,
};
use systemprompt_ui_views::drive::{CommentLine, RevisionLine, ThreadAct, When};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct WorkspaceApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub width: f32,
    pub doc: WorkspaceDocument,
    pub drawer: DrawerTabsState,
    pub popup: AnchoredState,
    pub note: TextEdit,
    pub reply: MentionState,
    pub intents: Vec<WorkspaceIntent>,
}

impl DrawerTabsHost for WorkspaceApp {
    fn drawer_tabs(&mut self) -> &mut DrawerTabsState {
        &mut self.drawer
    }
}

fn when(ago_ms: i64) -> When {
    When {
        ago_ms,
        absolute: "2 December 2026 at 09:10".to_owned(),
    }
}

fn line(id: &str, author: &str, body: &str) -> CommentLine {
    CommentLine {
        id: RowRef(id.to_owned()),
        author: author.to_owned(),
        body: body.to_owned(),
        when: when(120_000),
    }
}

pub(crate) fn thread(id: &str, paragraph: Option<usize>, resolved: bool) -> DocThread {
    DocThread {
        id: RowRef(id.to_owned()),
        anchor: Some(ThreadAnchor {
            paragraph,
            quote: "the renewal date".to_owned(),
        }),
        comments: vec![
            line(&format!("{id}-1"), "Ana", "Is this the date we agreed?"),
            line(&format!("{id}-2"), "Bram", "Yes, per the call."),
        ],
        resolved,
        replying: false,
        reply: ThreadAct::Idle,
        resolve: ThreadAct::Idle,
    }
}

pub(crate) fn document(body: DocBody) -> WorkspaceDocument {
    WorkspaceDocument {
        id: RowRef("doc-1".to_owned()),
        name: "Supplier contract".to_owned(),
        locale: Locale::En,
        presence: vec![
            DocPresence {
                id: RowRef("u-ana".to_owned()),
                name: "Ana".to_owned(),
            },
            DocPresence {
                id: RowRef("u-bram".to_owned()),
                name: "Bram".to_owned(),
            },
        ],
        can_comment: true,
        can_share: true,
        can_rename: true,
        can_move: true,
        can_restore: true,
        head: None,
        outline: vec![
            DocHeading {
                id: RowRef("h-1".to_owned()),
                level: 1,
                text: "Terms".to_owned(),
            },
            DocHeading {
                id: RowRef("h-2".to_owned()),
                level: 2,
                text: "Renewal".to_owned(),
            },
        ],
        reading: Some(0),
        body,
        threads: DocThreads::Ready(vec![
            thread("t-1", Some(1), false),
            thread("t-2", None, true),
        ]),
        filter: CommentFilter::Open,
        comment: ThreadAct::Idle,
        people: vec![Person {
            id: "u-ana".to_owned(),
            name: "Ana".to_owned(),
        }],
        facts: vec![("Owner".to_owned(), "Ana".to_owned())],
        revisions: vec![RevisionLine {
            id: RowRef("r-1".to_owned()),
            label: "Revision 3".to_owned(),
            by: "Bram".to_owned(),
            when: when(3_600_000),
        }],
        panes: DocPanes::default(),
        presenting: false,
        format: "MD".to_owned(),
        save: None,
        menus: BarMenus::default(),
    }
}

pub(crate) fn markdown() -> DocBody {
    DocBody::Markdown(vec![
        "# Terms".to_owned(),
        "The contract renews on the renewal date unless either side ends it.".to_owned(),
    ])
}

impl WorkspaceApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass, window: (f32, f32)) -> Self {
        let t = tokens(brand, dark);
        let mut drawer = DrawerTabsState::from_tokens(t);
        drawer.select(DrawerTab::Comments);
        Self {
            brand,
            dark,
            size,
            width: window.0,
            doc: document(markdown()),
            drawer,
            popup: AnchoredState::default(),
            note: TextEdit::default(),
            reply: MentionState::default(),
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(app: &mut WorkspaceApp, intent: WorkspaceIntent) {
    app.intents.push(intent.clone());
    match intent {
        WorkspaceIntent::ShowOpenComments => app.doc.filter = CommentFilter::Open,
        WorkspaceIntent::ShowResolvedComments => app.doc.filter = CommentFilter::Resolved,
        WorkspaceIntent::CommentOn(_) => app.popup.offer(Anchor {
            x: 40.0,
            y: 120.0,
            w: 200.0,
            h: 20.0,
        }),
        WorkspaceIntent::ReplyTo(id) => {
            if let DocThreads::Ready(list) = &mut app.doc.threads {
                for th in list.iter_mut() {
                    th.replying = th.id == id;
                }
            }
        },
        WorkspaceIntent::Present => app.doc.presenting = true,
        WorkspaceIntent::ExitPresent => app.doc.presenting = false,
        WorkspaceIntent::ToggleNameMenu => app.doc.menus.name = !app.doc.menus.name,
        WorkspaceIntent::OpenTab(tab) => app.drawer.select(tab),
        _ => {},
    }
}

pub(crate) const HOST: WorkspaceHost<WorkspaceApp> = WorkspaceHost {
    popup: Access {
        state: |a| &mut a.popup,
        edit: |a| &mut a.note,
    },
    reply: |a| &mut a.reply,
    send: apply,
};

pub(crate) fn view(app: &WorkspaceApp, _: &mut Cx<WorkspaceApp>) -> El {
    let t = app.tokens();
    let mut layer = Vec::new();
    let parts = WorkspaceParts {
        drawer: &app.drawer,
        popup: &app.popup,
        note: &app.note,
        reply: &app.reply,
        size: app.size,
        width: app.width,
    };
    let editing = DocEditing {
        can_edit: false,
        editing: false,
        send: |_: &mut WorkspaceApp, _: DocModeIntent| {},
        editor: None,
    };
    let page = drive_workspace_editing(t, &app.doc, (parts, true), HOST, (editing, &mut layer));
    root(page, layer)
}
pub(crate) fn centre(app: &WorkspaceApp, _: &mut Cx<WorkspaceApp>) -> El {
    let t = app.tokens();
    let mut layer = Vec::new();
    let parts = WorkspaceParts {
        drawer: &app.drawer,
        popup: &app.popup,
        note: &app.note,
        reply: &app.reply,
        size: app.size,
        width: app.width,
    };
    let page = drive_workspace_centre(t, &app.doc, parts, HOST, &mut layer);
    root(page, layer)
}
