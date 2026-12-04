//! The open document's parts keyed by an index or an id, which the driven
//! window reports so a walk can wait on or press them: each thread's reply
//! and resolve, the outline's headings and the comment marks beside the
//! document, the share panel's people, invite choices and links, the
//! workbook's tabs and cells in view, and the deck's filmstrip.

use systemprompt_ui_views::drive::share::ShareLevel;

use systemprompt_ui_views::drive::workspace::margin_threads;

use super::super::super::LiveApp;
use super::workspace::{document, found};

// Why: the cells a walk presses lie in the first screens of the grid; past
// them a cell is reached by scrolling, which a walk does by key.
const CELL_ROWS: usize = 40;
const CELL_COLS: usize = 26;

fn threads(app: &LiveApp, keys: &mut Vec<String>) {
    let Some(reader) = app.drive.section.reader.as_ref() else {
        return;
    };
    for comment in reader
        .comments
        .iter()
        .flatten()
        .filter(|c| c.parent.is_none())
    {
        // Why: the parts a thread draws as it stands: a resolved one only
        // Reopen, one being answered its send and cancel in place of Reply.
        let id = comment.id.as_str();
        if comment.resolved {
            keys.push(format!("thread-reopen-{id}"));
            continue;
        }
        keys.push(format!("thread-resolve-{id}"));
        if reader.replying.as_ref() == Some(&comment.id) {
            keys.extend([format!("reply-send-{id}"), format!("reply-cancel-{id}")]);
        } else {
            keys.push(format!("thread-reply-{id}"));
        }
    }
}

// Why: the outline's headings and the marks, as the workspace draws them
// for the open document, whether it is read or edited.
fn outline_and_marks(app: &LiveApp, keys: &mut Vec<String>) {
    let Some(open) = app.drive.open.as_ref() else {
        return;
    };
    let doc = document(app, &open.id, &open.name);
    // Why: the headings are drawn only while the rail is wanted or the
    // flyout is open.
    if doc.panes.outline || doc.panes.over {
        keys.extend((0..doc.outline.len()).map(|n| format!("outline-item-{n}")));
    }
    keys.extend(
        margin_threads(&doc)
            .into_iter()
            .map(|(n, _)| format!("comment-mark-{n}")),
    );
}

fn share(app: &LiveApp, keys: &mut Vec<String>) {
    if !app.drive.ui.share.open {
        return;
    }
    keys.extend((0..found(app).len()).map(|n| format!("share-invite-option-{n}")));
    let users = app
        .drive
        .actions
        .grants
        .iter()
        .filter(|g| g.subject_kind == "user")
        .map(|g| g.subject_value.as_str());
    for user in users {
        keys.push(format!("share-person-{user}"));
        keys.push(format!("share-level-{user}"));
        keys.extend(
            ShareLevel::GRANTED
                .iter()
                .map(|level| format!("share-role-{user}-{}", level.key())),
        );
        keys.push(format!("share-role-{user}-owner"));
        keys.push(format!("share-role-{user}-remove"));
    }
    for link in app
        .drive
        .actions
        .links
        .iter()
        .filter(|l| l.revoked_at.is_none())
    {
        let id = link.id.as_str();
        keys.push(format!("share-link-revoke-{id}"));
        keys.push(format!("share-link-confirm-{id}"));
    }
}

fn desks(app: &LiveApp, keys: &mut Vec<String>) {
    let desks = &app.drive.ui.desks;
    if let Some(desk) = desks.sheet.as_ref() {
        let sheets = desk.state().pages().len();
        keys.extend((0..sheets).map(|n| format!("sheet-tab-{n}")));
        keys.extend((0..sheets).map(|n| format!("sheet-rename-{n}")));
        for row in 0..CELL_ROWS {
            keys.extend((0..CELL_COLS).map(|col| format!("sc{row}-{col}")));
        }
    }
    if let Some(desk) = desks.deck.as_ref() {
        let slides = desk.deck().slides.len();
        keys.extend((0..slides).map(|n| format!("slides-film-{n}")));
    }
}

#[must_use]
pub fn part_keys(app: &LiveApp) -> Vec<String> {
    let mut keys = Vec::new();
    threads(app, &mut keys);
    outline_and_marks(app, &mut keys);
    share(app, &mut keys);
    desks(app, &mut keys);
    keys
}
