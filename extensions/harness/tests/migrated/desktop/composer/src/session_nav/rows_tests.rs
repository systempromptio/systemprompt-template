//! Which replies make a transcript row: a reply with nothing to show is a row
//! only while it is the live end of a running session.

use systemprompt_engine::store::SessionId;
use systemprompt_harness_views::transcript::rows::row_keys;

use crate::transcript_client::fixtures::{assistant, entry, text, user};

#[test]
fn a_reply_with_nothing_to_show_is_a_row_only_while_it_is_live() {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let reply = assistant(&id, &prompt.id);
    let messages = vec![
        entry(
            prompt.clone(),
            vec![text(&id, &prompt.id, "Are you there?")],
        ),
        entry(reply, Vec::new()),
    ];
    let live: Vec<usize> = row_keys(&messages, true)
        .iter()
        .map(|key| key.index)
        .collect();
    let idle: Vec<usize> = row_keys(&messages, false)
        .iter()
        .map(|key| key.index)
        .collect();
    assert_eq!(live, [0, 1]);
    assert_eq!(idle, [0]);
}
