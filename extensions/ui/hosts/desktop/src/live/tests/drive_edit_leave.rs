//! Leaving a document the instance refused to let go cleanly: after
//! updates were sent the browser says the last changes may not have been
//! saved and offers Retry, which joins again and leaves; with nothing sent
//! a refused leave says nothing.

use systemprompt_drive::client::CollabJoinMode;
use systemprompt_ui_sections::drive::DriveProblem as Problem;
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::editor::{EditCommand, EditMark};
use systemprompt_ui_views::drive::browser::{BrowserIntent, BrowserNotice};

use super::super::LiveApp;
use super::super::drive::edit::{EditEffect, EditEvent, JoinRefusal, on_event};
use super::super::drive::ui::{browser_intent, browser_page};
use super::drive_desks::{Server, doc_id, edits, opened, pump, settle};

const REFUSED: Problem = Problem::Instance(InstanceFault::Forbidden);

fn left(app: &mut LiveApp) {
    app.drive.open = None;
    settle(app);
    assert!(
        edits(app)
            .iter()
            .any(|e| matches!(e, EditEffect::Leave { .. }))
    );
    on_event(
        app,
        EditEvent::Left {
            id: doc_id(),
            result: Err(REFUSED),
        },
    );
}

fn unsaved(app: &LiveApp) -> bool {
    matches!(
        browser_page(app, 1.0).notice,
        Some(BrowserNotice::Unsaved { .. })
    )
}

#[test]
fn a_refused_leave_after_updates_is_told_and_retry_joins_and_leaves() {
    let mut server = Server::text();
    let mut app = opened("markdown", "text/markdown", &mut server);
    app.drive.ui.edit.editor.command(&EditCommand::SelectAll);
    app.drive
        .ui
        .edit
        .editor
        .command(&EditCommand::ToggleMark(EditMark::Bold));
    settle(&mut app);
    assert!(
        pump(&mut app, &mut server, &mut []) > 0,
        "an update was sent"
    );
    left(&mut app);
    assert!(unsaved(&app));
    browser_intent(&mut app, BrowserIntent::RetryLeave);
    assert!(!unsaved(&app));
    let asked = edits(&mut app);
    assert!(
        asked.iter().any(|e| matches!(
            e,
            EditEffect::Join {
                mode: CollabJoinMode::Edit,
                ..
            }
        )),
        "{asked:?}"
    );
    let generation = asked
        .iter()
        .find_map(|e| match e {
            EditEffect::Join { generation, .. } => Some(*generation),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a join"));
    on_event(
        &mut app,
        EditEvent::Joined {
            id: doc_id(),
            generation,
            result: Err(JoinRefusal::Failed),
        },
    );
    assert!(unsaved(&app), "a refused rejoin is told again");
    browser_intent(&mut app, BrowserIntent::RetryLeave);
    pump(&mut app, &mut server, &mut []);
    assert_eq!(
        app.drive.ui.edit.leaving,
        Some(doc_id()),
        "joined, then left"
    );
    on_event(
        &mut app,
        EditEvent::Left {
            id: doc_id(),
            result: Ok(()),
        },
    );
    assert!(!unsaved(&app));
    assert_eq!(app.drive.ui.edit.leaving, None);
}

#[test]
fn a_refused_leave_with_nothing_sent_says_nothing() {
    let mut server = Server::text();
    let mut app = opened("markdown", "text/markdown", &mut server);
    left(&mut app);
    assert!(!unsaved(&app));
}
