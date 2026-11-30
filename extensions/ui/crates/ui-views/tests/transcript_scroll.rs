// The transcript's reading position: a 10,000-row session opens at its end
// with a bounded number of rows mounted, holds the row the reader is on when
// rows arrive while they are scrolled up, says how many wait below, and
// follows the end again from the affordance.

use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::transcript::TRANSCRIPT_KEY;

use crate::conv::fixture::{self, Reply, text};
use crate::conv::{BRAND, DESKTOP, Run, SessionHost, find, has, run_at};

// Why: the most rows the window may hold: Rune keeps about five viewports
// mounted, and a 768 pt viewport of the shortest rows is under 30.
const MOUNT_BOUND: usize = 300;

fn mounted(rt: &Runtime<SessionHost>) -> usize {
    rt.elements()
        .iter()
        .filter(|e| {
            e.path
                .split_once("transcript-rows/")
                .is_some_and(|(_, rest)| !rest.contains('/'))
        })
        .count()
}

fn settle(rt: &mut Runtime<SessionHost>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn scroll_up(rt: &mut Runtime<SessionHost>) {
    for _ in 0..8 {
        rt.wheel(DESKTOP.0 / 2.0, DESKTOP.1 / 3.0, 400.0);
        rt.frame(0.0);
    }
    settle(rt);
}

#[test]
fn ten_thousand_rows_open_at_the_end_with_a_bounded_window() {
    let convo = fixture::long(10_000);
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = convo.state();
    assert!(host.transcript.rows.len() >= 10_000);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let n = mounted(&rt);
    assert!(n > 0 && n < MOUNT_BOUND, "{n} rows mounted");
    assert_eq!(rt.scroll_at_bottom(TRANSCRIPT_KEY), Some(true));
}

#[test]
fn scrolled_up_the_row_in_view_holds_while_rows_arrive() {
    let mut convo = fixture::long(400);
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = convo.state();
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    scroll_up(&mut rt);
    assert_eq!(
        rt.scroll_at_bottom(TRANSCRIPT_KEY),
        Some(false),
        "the wheel scrolled up"
    );
    rt.update(|h, _| assert!(!h.transcript.following));
    let viewport = find(&rt, TRANSCRIPT_KEY).rect;
    let anchor = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.path
                .split_once("transcript-rows/")
                .is_some_and(|(_, r)| !r.contains('/'))
                && e.rect[1] > viewport[1]
                && e.rect[1] < viewport[1] + viewport[3] / 2.0
        })
        .expect("a row in view");
    let key = anchor.key.clone().expect("rows are keyed");
    convo.user("A new question while you read", &[]);
    convo.reply(Reply::live(vec![text("Answering it now")]));
    let rows = convo.rows();
    rt.update(move |h, tx| {
        tx.animated();
        h.transcript.set_rows(rows);
    });
    settle(&mut rt);
    let after = find(&rt, &key).rect;
    assert!(
        (after[1] - anchor.rect[1]).abs() < 0.5,
        "row moved from {} to {}",
        anchor.rect[1],
        after[1]
    );
    assert!(has(&rt, "new-below"), "the reader is told what waits below");
    Run::tap(&mut rt, "new-below");
    settle(&mut rt);
    assert_eq!(rt.scroll_at_bottom(TRANSCRIPT_KEY), Some(true));
    assert!(!has(&rt, "new-below"));
}

#[test]
fn a_streaming_reply_keeps_the_end_in_view() {
    let (mut convo, state) = fixture::streaming();
    let mut host = SessionHost::new(BRAND, true);
    host.transcript = state;
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    for i in 0..4 {
        if let Some(systemprompt_engine::store::PartBody::Text { text, .. }) = convo
            .messages
            .last_mut()
            .and_then(|m| m.parts.last_mut())
            .map(|p| &mut p.body)
        {
            {
                text.push_str(&format!(
                    " more words in chunk {i}, and a second sentence to wrap the line."
                ));
            }
        }
        let rows = convo.rows();
        rt.update(move |h, tx| {
            tx.animated();
            h.transcript.set_rows(rows);
        });
        settle(&mut rt);
        assert_eq!(
            rt.scroll_at_bottom(TRANSCRIPT_KEY),
            Some(true),
            "chunk {i} left the end"
        );
    }
}
