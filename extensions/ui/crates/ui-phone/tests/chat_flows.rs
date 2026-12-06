// A conversation's changes against core's scripted instance: the row the
// history lists is renamed, archived, found again in the archived view and
// deleted there, each press going through the Conversation section and the
// live client, each outcome read back from the instance.

use systemprompt_models::sessions::SessionState;
use systemprompt_scripted_instance::ScriptedInstance;
use systemprompt_ui_phone::PhoneState;
use systemprompt_ui_phone::components::theme::rune::{Runtime, TextEdit};
use systemprompt_ui_sections::conversation::ConversationIntent as I;
use systemprompt_ui_sections::conversation::model::SessionKind;
use systemprompt_ui_sections::row::RowRef;

use crate::flows::{phone, session_in, sign_in, until};
use crate::support::{has, settle, tap};

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_is_renamed_archived_restored_from_the_archive_and_deleted() {
    let (context, script) = session_in(SessionState::Completed);
    let instance = ScriptedInstance::builder()
        .session(script)
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    let row = RowRef(context.to_string());
    let listed = row.clone();
    until(&mut rt, "the conversation listed", move |s| {
        let found = s.conversation.sessions.row(&listed);
        found.is_some_and(|found| found.kind == SessionKind::Chat)
    })
    .await;

    the_conversation_is_renamed(&mut rt, &instance, &row).await;

    let archive = row.clone();
    rt.update(move |s, _| s.conversation_intent(I::Archive(archive)));
    let gone = row.clone();
    // The instance still lists the session as a run until its runs are
    // read again, so the conversation is what leaves the list.
    until(&mut rt, "the archived conversation gone", move |s| {
        let list = &s.conversation.sessions;
        let chat = list
            .row(&gone)
            .filter(|found| found.kind == SessionKind::Chat);
        list.changing.is_empty() && chat.is_none()
    })
    .await;

    rt.update(|s, _| s.conversation_intent(I::ShowArchived(true)));
    let kept = row.clone();
    until(&mut rt, "the archived view", move |s| {
        let list = &s.conversation.sessions;
        list.archived && list.row(&kept).is_some()
    })
    .await;

    let delete = row.clone();
    rt.update(move |s, _| {
        s.conversation_intent(I::AskDelete(delete));
        s.conversation_intent(I::ConfirmDelete);
    });
    let deleted = row.clone();
    until(&mut rt, "the deleted row gone", move |s| {
        let list = &s.conversation.sessions;
        list.archived && list.changing.is_empty() && list.row(&deleted).is_none()
    })
    .await;
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

// Why: each sheet rises on its spring before a row in it is pressed, so the
// press lands on the row and not where the rising sheet has not reached; the
// press, the request reaching the instance and the answer reaching the list
// are waited on apart, so a stall names the half that stalled.
#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn the_conversation_is_renamed(
    rt: &mut Runtime<PhoneState>,
    instance: &ScriptedInstance,
    row: &RowRef,
) {
    let menu = row.clone();
    rt.update(move |s, _| s.conversation_intent(I::OpenMenu(menu)));
    settle(rt);
    assert!(has(rt, "session-rename") && has(rt, "session-archive") && has(rt, "session-delete"));
    tap(rt, "session-rename");
    let opened = row.clone();
    until(rt, "the rename sheet open", move |s| {
        s.conversation.renaming.as_ref() == Some(&opened) && s.conversation.menu.is_none()
    })
    .await;
    settle(rt);
    rt.update(|s, _| s.conversation.rename = TextEdit::new("Green build"));
    rt.frame(1.0 / 60.0);
    tap(rt, "rename-save");
    let drawn = row.clone();
    until(rt, "the new title drawn", move |s| {
        s.conversation.renaming.is_none()
            && s.conversation
                .sessions
                .row(&drawn)
                .is_some_and(|found| found.title == "Green build")
    })
    .await;
    let title = format!("/api/v1/sessions/{}/title", row.0);
    until(rt, "the rename sent", |_| {
        instance.requests().iter().any(|sent| sent.path == title)
    })
    .await;
    let renamed = row.clone();
    until(rt, "the new title kept", move |s| {
        let list = &s.conversation.sessions;
        list.changing.is_empty()
            && list
                .row(&renamed)
                .is_some_and(|found| found.title == "Green build")
    })
    .await;
}
