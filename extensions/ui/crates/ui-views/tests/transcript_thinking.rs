// DynWork patch 5: a streaming thought carries how long it has run, from
// its part's start to the build, and its header says it in whole seconds in
// the reader's language; a finished thought carries none.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_models::session::MessageWithParts;
use systemprompt_ui_views::transcript::{RowKind, Source, rows_from};

use crate::conv::fixture::{Convo, Reply, reasoning};

const START: i64 = 1_700_000_000_000;

fn elapsed(messages: &[MessageWithParts], now_ms: i64) -> Vec<Option<i64>> {
    rows_from(Source {
        messages,
        records: &[],
        held: &BTreeSet::new(),
        first_tokens: &BTreeMap::new(),
        now_ms,
        earlier: 0,
    })
    .into_iter()
    .filter_map(|row| match row.kind {
        RowKind::Reasoning { elapsed_ms, .. } => Some(elapsed_ms),
        _ => None,
    })
    .collect()
}

fn thinking(done: bool) -> Convo {
    let mut c = Convo::new(START);
    let parts = vec![reasoning("Reading the logs first.")];
    let reply = if done {
        Reply::done(parts, 100)
    } else {
        Reply::live(parts)
    };
    c.user("Why does it fail?", &[]).reply(reply);
    for part in &mut c.messages[1].parts {
        part.created_at = START;
    }
    c
}

#[test]
fn patch_a_streaming_thought_carries_the_time_since_it_started() {
    let c = thinking(false);
    assert_eq!(elapsed(&c.messages, START + 2_400), [Some(2_400)]);
}

#[test]
fn patch_a_finished_thought_carries_no_running_time() {
    let c = thinking(true);
    assert_eq!(elapsed(&c.messages, START + 2_400), [None]);
}
