// A title this phone made from a chat's first prompt is kept on the device:
// after a relaunch the drawer heads that chat as its page did, and signing
// out forgets every one.

use systemprompt_ui_phone::DevicePlatform;
use systemprompt_ui_phone::state::titles::TITLES_KEY;
use systemprompt_ui_sections::conversation::sessions::SessionsHeard;
use systemprompt_ui_sections::conversation::{ConversationAnswer, answer};

use crate::support::{COMPACT, context, find, row_of, run, session_row, signed_in};

#[test]
fn a_kept_title_heads_an_unnamed_chat_in_the_drawer_after_a_relaunch() {
    let (mut state, platform) = signed_in(COMPACT);
    let kept = format!("{}\tDraft the release notes", context(1));
    assert!(platform.write_kept(TITLES_KEY, &kept));
    state.restore_titles();
    let rows = vec![
        session_row(1, "developer_agent", "developer_agent", 5),
        session_row(2, "Renamed by hand", "developer_agent", 9),
    ];
    answer(
        &mut state,
        ConversationAnswer::Sessions(Box::new(SessionsHeard {
            rows,
            archived: false,
            more: false,
        })),
    );
    state.drawer.open();
    let rt = run(state, COMPACT, false);
    let titled = find(&rt, &format!("session-{}", context(1))).label;
    assert!(
        titled
            .as_deref()
            .is_some_and(|l| l.contains("Draft the release notes")),
        "the kept title heads the row: {titled:?}"
    );
    let named = find(&rt, &format!("session-{}", context(2))).label;
    assert!(
        named
            .as_deref()
            .is_some_and(|l| l.contains("Renamed by hand")),
        "a title the instance holds wins: {named:?}"
    );
}

#[test]
fn a_made_title_is_written_to_the_device_and_signing_out_forgets_it() {
    let (mut state, platform) = signed_in(COMPACT);
    let titles = &mut state.conversation.sessions.derived;
    titles.insert(row_of(1), "Draft the release notes".to_owned());
    state.keep_titles();
    assert_eq!(
        platform.read_kept(TITLES_KEY),
        Some(format!("{}\tDraft the release notes", context(1)))
    );
    systemprompt_ui_phone::bind::signed_out(&mut state);
    assert_eq!(platform.read_kept(TITLES_KEY), Some(String::new()));
}
