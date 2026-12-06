//! Each press in the editor's chrome, its collab parts and the mode switch
//! carried out: an editing intent becomes the kit's command, the chrome's
//! own menus stay in the chrome, and Retry, Read and Edit reach the session.

use systemprompt_drive::collab::session::CollabEvent;
use systemprompt_ui_views::accounts::AccountsIntent;
use systemprompt_ui_views::components::anchored_popover::Anchor;
use systemprompt_ui_views::components::editor::{BlockKind, EditCommand};
use systemprompt_ui_views::drive::workspace::DocModeIntent;
use systemprompt_ui_views::editor::collab::CollabIntent;
use systemprompt_ui_views::editor::{EditorIntent, Insertion};

use super::super::super::LiveApp;
use super::apply::feed;
use super::chrome::{kind_of, mark_of};
use super::follow::follow;
use super::menus;

// Why: a new table is the web toolbar's, three by three with a header row.
const TABLE: (usize, usize) = (3, 3);

const fn insertion(what: Insertion) -> EditCommand {
    match what {
        Insertion::Divider => EditCommand::InsertAtom(BlockKind::Divider),
        Insertion::PageBreak => EditCommand::InsertAtom(BlockKind::PageBreak),
        Insertion::Table => EditCommand::InsertTable {
            rows: TABLE.0,
            cols: TABLE.1,
        },
    }
}

// Why: the popover shows over the middle of the window; the selection's own
// place is the view's, not the reducer's.
pub(super) fn middle(app: &LiveApp) -> Anchor {
    let frame = app.window.frame;
    Anchor {
        x: frame.width / 2.0,
        y: frame.height / 2.0,
        w: f32::default(),
        h: f32::default(),
    }
}

fn edit_link(app: &mut LiveApp) {
    let at = middle(app);
    let edit = &mut app.drive.ui.edit;
    edit.address.text = edit.chrome.link.clone().unwrap_or_default();
    edit.link.offer(at);
}

fn save_link(app: &mut LiveApp) -> EditCommand {
    let edit = &mut app.drive.ui.edit;
    let address = std::mem::take(&mut edit.address.text);
    edit.link.close();
    let href = address.trim();
    EditCommand::SetLink((!href.is_empty()).then(|| href.to_owned()))
}

// Why: the comment popup takes the paragraph the caret is in.
fn comment(app: &mut LiveApp) {
    let at = middle(app);
    let block = app.drive.ui.edit.editor.doc().caret().block;
    let node = super::super::ui::comment_anchor(app, block);
    let ui = &mut app.drive.ui.workspace;
    ui.comment_on = Some(block);
    ui.comment_node = node;
    ui.popup_thread = None;
    ui.popup.offer(at);
}

fn toggle_source(app: &mut LiveApp) {
    let edit = &mut app.drive.ui.edit;
    let markdown = edit
        .chrome
        .source
        .is_none()
        .then(|| edit.joined_markdown())
        .flatten();
    edit.chrome.show_source(markdown);
}

const fn command(intent: &EditorIntent) -> Option<EditCommand> {
    Some(match intent {
        EditorIntent::Undo => EditCommand::Undo,
        EditorIntent::Redo => EditCommand::Redo,
        EditorIntent::SetStyle(style) => EditCommand::SetKind(kind_of(*style)),
        EditorIntent::ToggleMark(mark) => EditCommand::ToggleMark(mark_of(*mark)),
        EditorIntent::ClearFormat => EditCommand::ClearMarks,
        EditorIntent::Indent => EditCommand::Indent,
        EditorIntent::Outdent => EditCommand::Outdent,
        EditorIntent::Insert(what) => insertion(*what),
        EditorIntent::RemoveLink => EditCommand::SetLink(None),
        EditorIntent::AddRow => EditCommand::InsertRow { below: true },
        EditorIntent::RemoveRow => EditCommand::DeleteRow,
        EditorIntent::AddColumn => EditCommand::InsertColumn { after: true },
        EditorIntent::RemoveColumn => EditCommand::DeleteColumn,
        _ => return None,
    })
}

pub fn editor_intent(app: &mut LiveApp, intent: EditorIntent) {
    tracing::debug!(surface = "drive-editor", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let slash_pick = intent == EditorIntent::MenuPick && app.drive.ui.edit.chrome.slash.is_some();
    let Some(intent) = app.drive.ui.edit.chrome.take(intent) else {
        return;
    };
    if slash_pick {
        menus::strip_slash(app);
    }
    let run = match intent {
        EditorIntent::EditLink => {
            edit_link(app);
            None
        },
        EditorIntent::SaveLink => Some(save_link(app)),
        EditorIntent::Comment => {
            comment(app);
            None
        },
        EditorIntent::ToggleSource => {
            toggle_source(app);
            None
        },
        EditorIntent::Retry => {
            feed(app, CollabEvent::RetryNow);
            None
        },
        EditorIntent::PickPerson(person) => {
            menus::mention(app, &person);
            None
        },
        EditorIntent::ToggleHeaderRow => {
            menus::header_row(app);
            None
        },
        other => command(&other),
    };
    if let Some(run) = run {
        app.drive.ui.edit.editor.command(&run);
    }
}

pub fn collab_intent(app: &mut LiveApp, intent: CollabIntent) {
    match intent {
        CollabIntent::RetryNow => feed(app, CollabEvent::RetryNow),
        // Why: the kit's view keeps its scroll to itself; following a caret
        // waits on a scroll hook there.
        CollabIntent::FollowPeer(row) => {
            tracing::debug!(peer = %row.0, "following a caret is not joined yet");
        },
        CollabIntent::SignIn => {
            super::super::super::accounts::intent(app, AccountsIntent::RenewSession);
        },
    }
}

pub fn mode_intent(app: &mut LiveApp, intent: DocModeIntent) {
    let open = app.drive.open.as_ref().map(|o| o.id.clone());
    match intent {
        DocModeIntent::Read => {
            app.drive.ui.edit.reading = open;
            follow(app);
        },
        DocModeIntent::Edit => {
            app.drive.ui.edit.reading = None;
            follow(app);
        },
    }
}
