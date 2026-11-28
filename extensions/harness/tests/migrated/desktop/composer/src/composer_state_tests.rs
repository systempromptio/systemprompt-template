//! The composer's window-free decisions: what Enter and Escape do, what a
//! submit sends, when send is ready, which hint the toolbar shows, when a
//! completion list opens and what choosing an entry writes.

use std::path::Path;

use systemprompt_engine::run::{AttachmentInput, CommandInfo, Delivery};
use systemprompt_engine::store::SessionId;
use systemprompt_harness_views::app::settings::DeliveryPref;
use systemprompt_harness_views::composer::drafts::{Attachment, Draft, Drafts, remove};
use systemprompt_harness_views::composer::popup::{Popup, PopupItem, PopupKind};
use systemprompt_harness_views::composer::state::{
    Accepted, EscapeAction, Hint, accept, enter, escape, hint, open_popup, popup_has_items, ready,
    submission,
};

use crate::TestResult;

fn command(name: &str) -> CommandInfo {
    CommandInfo {
        name: name.to_owned(),
        description: None,
        builtin: false,
    }
}

fn files() -> Vec<String> {
    ["src/main.rs", "src/lib.rs", "docs/readme.md"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[test]
fn enter_sends_shift_enter_does_not_and_the_modifier_takes_the_other_delivery() {
    assert_eq!(enter(true, false, false), Some(false));
    assert_eq!(enter(true, true, false), Some(true));
    assert_eq!(enter(true, false, true), None);
    assert_eq!(enter(false, false, false), None);
    assert_eq!(enter(false, true, false), Some(false));
}

#[test]
fn a_follow_up_steers_or_queues_by_the_shortcut_and_the_preference() {
    let text = |pref, alternate| submission("next", &[], pref, alternate).map(|sent| sent.delivery);
    assert_eq!(text(DeliveryPref::Steer, false), Some(Delivery::Steer));
    assert_eq!(text(DeliveryPref::Steer, true), Some(Delivery::Queue));
    assert_eq!(text(DeliveryPref::Queue, false), Some(Delivery::Queue));
    assert_eq!(text(DeliveryPref::Queue, true), Some(Delivery::Steer));
}

#[test]
fn escape_closes_an_open_list_before_it_stops_a_run() {
    assert_eq!(escape(true, true), EscapeAction::ClosePopup);
    assert_eq!(escape(false, true), EscapeAction::Stop);
    assert_eq!(escape(false, false), EscapeAction::Pass);
}

#[test]
fn an_empty_submit_sends_nothing_and_a_prompt_keeps_its_files() -> TestResult {
    assert!(submission(" \n\t", &[], DeliveryPref::Steer, false).is_none());
    let file = Attachment::file(Path::new("/work/plan.md"));
    let sent = submission(
        "look  \n",
        std::slice::from_ref(&file),
        DeliveryPref::Steer,
        false,
    );
    let sent = sent.ok_or("a prompt with text is sent")?;
    assert_eq!(sent.text, "look");
    assert_eq!(sent.attachments, vec![file.input.clone()]);
    assert!(submission("", &[file], DeliveryPref::Steer, false).is_some());
    Ok(())
}

#[test]
fn send_is_ready_only_with_a_model_and_something_written() {
    let file = Attachment::file(Path::new("/work/plan.md"));
    assert!(ready(true, "hi", &[]));
    assert!(ready(true, " ", std::slice::from_ref(&file)));
    assert!(!ready(true, "  ", &[]));
    assert!(!ready(false, "hi", &[file]));
}

#[test]
fn the_toolbar_hint_follows_the_run_the_enter_setting_and_the_preference() {
    assert_eq!(hint(false, true, DeliveryPref::Queue), Hint::Idle);
    assert_eq!(hint(false, false, DeliveryPref::Steer), Hint::IdleCtrl);
    assert_eq!(hint(true, true, DeliveryPref::Steer), Hint::Steer);
    assert_eq!(hint(true, false, DeliveryPref::Queue), Hint::Queue);
}

#[test]
fn a_trigger_inside_a_word_or_directly_before_whitespace_opens_nothing() {
    let commands = [command("compact")];
    assert!(open_popup("mail@exa", 8, &commands, &files()).is_none());
    assert!(open_popup("see @ x", 6, &commands, &files()).is_none());
    assert!(open_popup("/ x", 2, &commands, &files()).is_none());
    assert!(open_popup("see @ma", 7, &commands, &files()).is_some());
}

#[test]
fn typing_a_slash_lists_matching_commands_prefix_matches_first() -> TestResult {
    let commands = [command("recompact"), command("compact"), command("help")];
    let popup = open_popup("/comp", 5, &commands, &files()).ok_or("a slash opens the list")?;
    assert_eq!(popup.kind, PopupKind::Slash);
    let names: Vec<&str> = popup.items.iter().map(|item| item.value.as_str()).collect();
    assert_eq!(names, ["compact", "recompact"]);
    Ok(())
}

#[test]
fn the_lists_fill_in_from_commands_and_files_that_arrive_later() -> TestResult {
    let empty = open_popup("/", 1, &[], &[]).ok_or("the list opens before commands arrive")?;
    assert!(!popup_has_items(Some(&empty)));
    let filled = open_popup("/", 1, &[command("help")], &[]).ok_or("the list opens")?;
    assert!(popup_has_items(Some(&filled)));
    let files_later = open_popup("@", 1, &[], &files()).ok_or("an @ opens the file list")?;
    assert_eq!(files_later.items.len(), 3);
    Ok(())
}

#[test]
fn completing_a_mention_replaces_only_the_typed_mention() -> TestResult {
    let text = "é\tsee @ma rest";
    let cursor = text.find(" rest").ok_or("the fixture has a tail")?;
    let popup = open_popup(text, cursor, &[], &files()).ok_or("the mention list opens")?;
    let Some(Accepted::Mention {
        text: next,
        caret,
        attachment,
    }) = accept(&popup, None, text, cursor)
    else {
        return Err("choosing a file writes a mention".into());
    };
    assert_eq!(next, "é\tsee @src/main.rs  rest");
    assert_eq!(&next[..caret], "é\tsee @src/main.rs ");
    assert_eq!(attachment, Attachment::mention("src/main.rs"));
    Ok(())
}

#[test]
fn choosing_a_command_writes_it_with_a_trailing_space() -> TestResult {
    let popup = open_popup("/he", 3, &[command("help")], &[]).ok_or("the list opens")?;
    assert_eq!(
        accept(&popup, Some(0), "/he", 3),
        Some(Accepted::Command("/help ".to_owned()))
    );
    assert_eq!(accept(&popup, Some(5), "/he", 3), None);
    Ok(())
}

#[test]
#[ignore = "parity ledger: choosing a slash command replaces the whole prompt, so text already typed after it is dropped"]
fn a_chosen_command_keeps_the_text_after_it() -> TestResult {
    let text = "/he the arguments";
    let popup = open_popup(text, 3, &[command("help")], &[]).ok_or("the list opens")?;
    assert_eq!(
        accept(&popup, None, text, 3),
        Some(Accepted::Command("/help the arguments".to_owned()))
    );
    Ok(())
}

fn list(count: usize) -> Popup {
    Popup {
        kind: PopupKind::Slash,
        items: (0..count)
            .map(|index| PopupItem {
                value: index.to_string(),
                detail: None,
                builtin: false,
            })
            .collect(),
        selected: 0,
    }
}

#[test]
#[ignore = "parity ledger: the completion highlight wraps at both ends instead of stopping there"]
fn the_completion_highlight_stops_at_both_ends() {
    let mut popup = list(3);
    popup.step(-1);
    assert_eq!(popup.selected, 0);
    popup.step(5);
    assert_eq!(popup.selected, 2);
}

#[test]
fn an_attachment_is_removed_by_its_chip_and_a_stale_index_changes_nothing() {
    let mut attachments = vec![
        Attachment::file(Path::new("/a.png")),
        Attachment::file(Path::new("/b.pdf")),
    ];
    assert!(remove(&mut attachments, 0));
    assert!(!remove(&mut attachments, 3));
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].label, "b.pdf");
    assert_eq!(attachments[0].input, AttachmentInput::Path("/b.pdf".into()));
}

#[test]
fn switching_session_keeps_the_leaving_draft_and_brings_back_the_arriving_one() {
    let mut drafts = Drafts::default();
    let first = SessionId::mint(&crate::IDS);
    let second = SessionId::mint(&crate::IDS);
    let draft = |text: &str| Draft {
        text: text.to_owned(),
        attachments: vec![Attachment::file(Path::new("/x.md"))],
    };
    assert!(
        drafts
            .switch(Some(first.clone()), Some(&second), draft("one"))
            .is_empty()
    );
    let back = drafts.switch(Some(second), Some(&first), draft("two"));
    assert_eq!(back, draft("one"));
}
