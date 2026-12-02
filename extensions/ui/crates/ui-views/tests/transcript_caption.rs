// The caption row under a reply, as the rows are built: one for each
// finished reply, carrying what core stamped (its whole time and its tokens
// in, cached and out) and the first-token time the host measured for it;
// none while a reply still streams, and none in place of a reply's error.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_screens::store::{Message, MessageWithParts, Usage};
use systemprompt_ui_views::transcript::{ReplyFigures, RowKind, Source, rows_from};

use crate::conv::fixture::{Convo, Reply, text};

const START: i64 = 1_700_000_000_000;
const MINUTE: i64 = 60_000;

fn captions(messages: &[MessageWithParts], first: &BTreeMap<String, i64>) -> Vec<ReplyFigures> {
    rows_from(Source {
        messages,
        records: &[],
        held: &BTreeSet::new(),
        first_tokens: first,
        now_ms: START + 10 * MINUTE,
        earlier: 0,
    })
    .into_iter()
    .filter_map(|row| match row.kind {
        RowKind::Usage { figures, .. } => Some(figures),
        _ => None,
    })
    .collect()
}

fn finished() -> Convo {
    let mut c = Convo::new(START);
    c.user("How is search doing?", &[])
        .reply(Reply::done(vec![text("Clicks are up.")], 20_000));
    c
}

#[test]
fn a_finished_reply_has_a_caption_from_what_core_stamped() {
    let c = finished();
    assert_eq!(
        captions(&c.messages, &BTreeMap::new()),
        [ReplyFigures {
            first_ms: None,
            took_ms: Some(MINUTE),
            input: 15_000,
            cached: 0,
            output: 5_000,
        }]
    );
}

#[test]
fn the_first_token_time_is_the_one_the_host_measured_for_that_reply() {
    let c = finished();
    let reply = c.messages[1].message.id().as_str().to_owned();
    let mut first = BTreeMap::from([(reply, 820)]);
    first.insert("msg_someone_else".to_owned(), 5);
    let said = captions(&c.messages, &first);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].first_ms, Some(820));
}

#[test]
fn the_cached_share_is_never_more_than_the_input() {
    let mut c = finished();
    let Message::Assistant(reply) = &mut c.messages[1].message else {
        panic!("the reply");
    };
    reply.usage = Usage {
        input: 1_000,
        output: 10,
        cache_read: 4_000,
        ..Usage::default()
    };
    let said = captions(&c.messages, &BTreeMap::new());
    assert_eq!((said[0].input, said[0].cached), (1_000, 1_000));
}

#[test]
fn a_reply_still_streaming_has_no_caption() {
    let mut c = Convo::new(START);
    c.user("How is search doing?", &[])
        .reply(Reply::live(vec![text("Clicks")]));
    assert!(captions(&c.messages, &BTreeMap::new()).is_empty());
}
