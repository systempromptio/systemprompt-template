// The live session's state machine, as the web workspace's session.js,
// contended.js and live.js behave: join with the mode fallback, coalesced
// posts one at a time in order, contention with the server's wait and its
// jitter, rejoin on a gap, a refusal or a resync, revoked access, reconnect
// backoff, and offline edits that flush in order once a join answers.

use systemprompt_identifiers::DocumentEditSessionId;
use systemprompt_ui_views::editor::collab::{
    CollabAccess, CollabEffect as E, CollabEvent as V, CollabJoinAnswer, CollabLink,
    CollabLiveSignal as Live, CollabMode, CollabNotice as N, CollabPushRefusal as R, CollabSession,
    FLUSH_MS, MAX_BACKOFF_MS, PresenceMode, RETRY_MS, backoff,
};

fn sid(n: u8) -> DocumentEditSessionId {
    DocumentEditSessionId::new(format!("00000000-0000-4000-8000-0000000000{n:02}"))
}

fn answer(n: u8, seq: i64, level: CollabAccess) -> V {
    V::Joined(CollabJoinAnswer {
        session: sid(n),
        seq,
        level,
    })
}

fn live() -> CollabSession {
    let mut s = CollabSession::new(CollabMode::Edit, 7);
    assert_eq!(s.apply(0, V::Start), vec![E::Join(CollabMode::Edit)]);
    let out = s.apply(5, answer(1, 3, CollabAccess::Edit));
    assert_eq!(
        out,
        vec![
            E::Reset { carry: vec![] },
            E::Announce(PresenceMode::Editing),
            E::OpenLive
        ]
    );
    assert_eq!(s.link(), CollabLink::Live);
    s
}

fn push(update: &[u8]) -> E {
    E::Push {
        session: sid(1),
        update: update.to_vec(),
    }
}

#[test]
fn start_joins_in_the_wanted_mode_and_goes_live() {
    let s = live();
    assert_eq!(s.notice(), N::Saved);
    assert_eq!(s.seq(), 3);
    assert!(s.editable());
    assert_eq!(s.session(), Some(&sid(1)));
    assert_eq!(s.level(), Some(CollabAccess::Edit));
}

#[test]
fn a_refused_mode_falls_back_to_comment_then_view_then_unavailable() {
    let mut s = CollabSession::new(CollabMode::Edit, 1);
    s.apply(0, V::Start);
    assert_eq!(s.notice(), N::Connecting);
    assert_eq!(
        s.apply(1, V::JoinForbidden),
        vec![E::Join(CollabMode::Comment)]
    );
    assert_eq!(
        s.apply(2, V::JoinForbidden),
        vec![E::Join(CollabMode::View)]
    );
    assert_eq!(s.apply(3, V::JoinForbidden), vec![]);
    assert_eq!(s.link(), CollabLink::Unavailable);
    assert_eq!(s.notice(), N::Unavailable);
    assert!(!s.editable());
}

#[test]
fn a_comment_join_is_read_only_and_announces_commenting() {
    let mut s = CollabSession::new(CollabMode::Edit, 1);
    s.apply(0, V::Start);
    s.apply(1, V::JoinForbidden);
    let out = s.apply(2, answer(1, 0, CollabAccess::Comment));
    assert!(out.contains(&E::Announce(PresenceMode::Commenting)));
    assert_eq!(s.notice(), N::CommentOnly);
    assert!(!s.editable());
    assert_eq!(s.apply(3, V::Local(vec![1])), vec![], "no edits are taken");
    assert_eq!(s.waiting(), 0);
}

#[test]
fn a_view_join_says_read_only() {
    let mut s = CollabSession::new(CollabMode::View, 1);
    s.apply(0, V::Start);
    s.apply(1, answer(1, 0, CollabAccess::View));
    assert_eq!(s.notice(), N::ReadOnly);
}

#[test]
fn local_edits_coalesce_for_the_flush_delay_then_post_one_at_a_time_in_order() {
    let mut s = live();
    assert_eq!(s.apply(10, V::Local(vec![1])), vec![E::Wake(10 + FLUSH_MS)]);
    s.apply(20, V::Local(vec![2]));
    assert_eq!(s.apply(69, V::Tick), vec![], "not before the delay");
    assert_eq!(s.apply(80, V::Tick), vec![push(&[1])]);
    assert_eq!(s.notice(), N::Saving);
    assert_eq!(s.apply(90, V::Local(vec![3])), vec![], "one post in flight");
    let out = s.apply(
        100,
        V::Pushed {
            seq: 4,
            missing: None,
        },
    );
    assert_eq!(out, vec![E::Wake(100 + FLUSH_MS)]);
    assert_eq!(s.notice(), N::Saved);
    assert_eq!(s.apply(160, V::Tick), vec![push(&[2])]);
    s.apply(
        170,
        V::Pushed {
            seq: 5,
            missing: None,
        },
    );
    assert_eq!(s.apply(230, V::Tick), vec![push(&[3])]);
    s.apply(
        240,
        V::Pushed {
            seq: 6,
            missing: None,
        },
    );
    assert_eq!(s.waiting(), 0);
    assert_eq!(s.seq(), 6);
}

#[test]
fn an_ack_with_missing_operations_imports_them() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(60, V::Tick);
    let out = s.apply(
        70,
        V::Pushed {
            seq: 9,
            missing: Some(vec![8, 8]),
        },
    );
    assert_eq!(out, vec![E::Import(vec![8, 8])]);
}

#[test]
fn contended_waits_the_servers_retry_after_plus_at_most_a_quarter() {
    for seed in 1..40 {
        let mut s = CollabSession::new(CollabMode::Edit, seed);
        s.apply(0, V::Start);
        s.apply(0, answer(1, 0, CollabAccess::Edit));
        s.apply(0, V::Local(vec![1]));
        s.apply(60, V::Tick);
        let out = s.apply(
            100,
            V::PushRefused(R::Contended {
                retry_after_ms: Some(400),
            }),
        );
        let [E::Wake(at)] = out.as_slice() else {
            panic!("one wake, not {out:?}");
        };
        assert!((500..600).contains(at), "{at} is 400 plus under 100");
        assert_eq!(s.notice(), N::Contended);
        assert_eq!(s.apply(at - 1, V::Tick), vec![]);
        assert_eq!(
            s.apply(at - 1, V::Local(vec![2])),
            vec![],
            "edits queue while held"
        );
        assert_eq!(
            s.apply(*at, V::Tick),
            vec![push(&[1])],
            "the same update again"
        );
    }
}

#[test]
fn contended_with_no_wait_given_falls_back_to_three_seconds() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(60, V::Tick);
    let out = s.apply(
        100,
        V::PushRefused(R::Contended {
            retry_after_ms: None,
        }),
    );
    let [E::Wake(at)] = out.as_slice() else {
        panic!("one wake");
    };
    assert!((100 + RETRY_MS..100 + RETRY_MS + RETRY_MS / 4).contains(at));
}

#[test]
fn the_jitter_replays_from_the_seed() {
    let wake = |seed| {
        let mut s = CollabSession::new(CollabMode::Edit, seed);
        s.apply(0, V::Start);
        s.apply(0, answer(1, 0, CollabAccess::Edit));
        s.apply(0, V::Local(vec![1]));
        s.apply(60, V::Tick);
        s.apply(
            60,
            V::PushRefused(R::Contended {
                retry_after_ms: Some(1000),
            }),
        )
    };
    assert_eq!(wake(11), wake(11));
}

#[test]
fn a_failed_post_says_unsaved_and_retries_after_three_seconds() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(60, V::Tick);
    assert_eq!(
        s.apply(70, V::PushRefused(R::Failed)),
        vec![E::Wake(70 + RETRY_MS)]
    );
    assert_eq!(s.notice(), N::Unsaved);
    assert_eq!(s.apply(70 + RETRY_MS, V::Tick), vec![push(&[1])]);
}

#[test]
fn a_rejoin_refusal_carries_every_unsent_edit_across_in_order() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(60, V::Tick);
    s.apply(61, V::Local(vec![2]));
    assert_eq!(
        s.apply(70, V::PushRefused(R::Rejoin)),
        vec![E::Join(CollabMode::Edit)]
    );
    assert_eq!(s.notice(), N::Reconnecting);
    assert_eq!(
        s.apply(80, V::Local(vec![3])),
        vec![],
        "typing during the join is kept"
    );
    let out = s.apply(90, answer(2, 10, CollabAccess::Edit));
    assert_eq!(
        out[0],
        E::Reset {
            carry: vec![vec![1], vec![2], vec![3]]
        }
    );
    assert!(
        !out.contains(&E::OpenLive),
        "the live channel is already open"
    );
    assert_eq!(s.session(), Some(&sid(2)));
    assert_eq!(
        s.waiting(),
        0,
        "the host writes the carry again as new local updates"
    );
}

#[test]
fn a_rejected_change_is_dropped_but_later_typing_carries() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(60, V::Tick);
    s.apply(70, V::PushRefused(R::Rejected));
    assert_eq!(s.notice(), N::Refused);
    s.apply(80, V::Local(vec![2]));
    let out = s.apply(90, answer(2, 0, CollabAccess::Edit));
    assert_eq!(
        out[0],
        E::Reset {
            carry: vec![vec![2]]
        }
    );
}

#[test]
fn access_lost_while_away_drops_the_carry_and_says_so() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(10, V::Online(false));
    s.apply(20, V::Online(true));
    let out = s.apply(30, answer(2, 0, CollabAccess::View));
    assert_eq!(out[0], E::Reset { carry: vec![] });
    assert_eq!(s.notice(), N::AccessChanged);
    assert!(!s.editable());
}

#[test]
fn a_remote_update_imports_and_a_gap_catches_up_with_a_fresh_join() {
    let mut s = live();
    let update = |seq| {
        V::Live(Live::Update {
            session: sid(1),
            seq,
            update: vec![9],
        })
    };
    assert_eq!(s.apply(0, update(4)), vec![E::Import(vec![9])]);
    assert_eq!(s.seq(), 4);
    let other = V::Live(Live::Update {
        session: sid(2),
        seq: 5,
        update: vec![9],
    });
    assert_eq!(
        s.apply(0, other),
        vec![],
        "another session's update is not ours"
    );
    assert_eq!(s.apply(0, update(7)), vec![E::Join(CollabMode::Edit)]);
    assert_eq!(s.notice(), N::CatchingUp);
    assert_eq!(s.apply(0, update(8)), vec![], "nothing imports mid-join");
}

#[test]
fn a_resync_rejoins_keeping_the_edits() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    assert_eq!(
        s.apply(1, V::Live(Live::Resync)),
        vec![E::Join(CollabMode::Edit)]
    );
    assert_eq!(s.notice(), N::CatchingUp);
    let out = s.apply(2, answer(1, 0, CollabAccess::Edit));
    assert_eq!(
        out[0],
        E::Reset {
            carry: vec![vec![1]]
        }
    );
}

#[test]
fn revoked_mid_edit_closes_the_channel_drops_the_queue_and_ends() {
    for revoke in [V::Live(Live::Revoked), V::PushRefused(R::Revoked)] {
        let mut s = live();
        s.apply(0, V::Local(vec![1]));
        s.apply(60, V::Tick);
        assert_eq!(s.apply(70, revoke), vec![E::CloseLive]);
        assert_eq!(s.link(), CollabLink::Revoked);
        assert_eq!(s.notice(), N::Revoked);
        assert!(!s.editable());
        assert_eq!(s.waiting(), 0);
        assert_eq!(s.apply(80, V::Local(vec![2])), vec![]);
        assert_eq!(s.apply(90, V::Online(true)), vec![]);
        assert_eq!(s.apply(100, V::RetryNow), vec![]);
    }
}

#[test]
fn a_dropped_channel_reconnects_with_doubling_backoff_up_to_thirty_seconds() {
    assert_eq!(
        (0..7).map(backoff).collect::<Vec<_>>(),
        vec![1000, 2000, 4000, 8000, 16000, 30000, 30000]
    );
    assert_eq!(backoff(80), MAX_BACKOFF_MS);
    for attempt in 61..=63 {
        assert_eq!(backoff(attempt), MAX_BACKOFF_MS, "attempt {attempt}");
    }
    let mut s = live();
    assert_eq!(s.apply(100, V::Live(Live::Dropped)), vec![E::Wake(1100)]);
    assert_eq!(s.notice(), N::Reconnecting);
    assert_eq!(s.apply(1099, V::Tick), vec![]);
    assert_eq!(
        s.apply(1100, V::Tick),
        vec![E::Join(CollabMode::Edit), E::OpenLive]
    );
    assert_eq!(s.apply(1200, V::JoinFailed), vec![E::Wake(1200 + 2000)]);
    s.apply(3200, V::Tick);
    assert_eq!(s.apply(3300, V::JoinFailed), vec![E::Wake(3300 + 4000)]);
    s.apply(7300, V::Tick);
    s.apply(7400, answer(3, 0, CollabAccess::Edit));
    assert_eq!(s.link(), CollabLink::Live);
    assert_eq!(s.notice(), N::Saved);
}

#[test]
fn retry_now_skips_the_backoff() {
    let mut s = live();
    s.apply(0, V::Live(Live::Dropped));
    assert_eq!(
        s.apply(10, V::RetryNow),
        vec![E::Join(CollabMode::Edit), E::OpenLive]
    );
}

#[test]
fn offline_edits_queue_and_flush_in_order_once_back() {
    let mut s = live();
    s.apply(0, V::Online(false));
    assert_eq!(s.link(), CollabLink::Offline);
    s.apply(1, V::Local(vec![1]));
    s.apply(2, V::Local(vec![2]));
    assert_eq!(s.apply(100, V::Tick), vec![], "nothing posts offline");
    assert_eq!(s.notice(), N::Offline { waiting: 2 });
    assert_eq!(
        s.apply(200, V::Online(true)),
        vec![E::Join(CollabMode::Edit)]
    );
    let out = s.apply(300, answer(2, 0, CollabAccess::Edit));
    assert_eq!(
        out[0],
        E::Reset {
            carry: vec![vec![1], vec![2]]
        }
    );
    assert_eq!(s.link(), CollabLink::Live);
}

#[test]
fn a_channel_drop_while_offline_waits_for_the_network() {
    let mut s = live();
    s.apply(0, V::Online(false));
    assert_eq!(s.apply(1, V::Live(Live::Dropped)), vec![]);
    assert_eq!(s.link(), CollabLink::Offline);
    assert_eq!(
        s.apply(2, V::Online(true)),
        vec![E::Join(CollabMode::Edit), E::OpenLive]
    );
}

#[test]
fn a_post_that_fails_offline_stays_queued() {
    let mut s = live();
    s.apply(0, V::Local(vec![1]));
    s.apply(60, V::Tick);
    s.apply(61, V::Online(false));
    assert_eq!(s.apply(62, V::PushRefused(R::Failed)), vec![]);
    assert_eq!(s.notice(), N::Offline { waiting: 1 });
}

#[test]
fn the_live_channel_opening_after_a_reconnect_says_saved() {
    let mut s = live();
    s.apply(0, V::Live(Live::Dropped));
    s.apply(1000, V::Tick);
    s.apply(1001, answer(1, 0, CollabAccess::Edit));
    s.apply(1002, V::Live(Live::Opened));
    assert_eq!(s.notice(), N::Saved);
}

#[test]
fn leaving_closes_the_channel_and_the_session_and_ignores_the_rest() {
    let mut s = live();
    assert_eq!(s.apply(0, V::Leave), vec![E::CloseLive, E::Leave(sid(1))]);
    assert_eq!(s.link(), CollabLink::Closed);
    assert_eq!(s.apply(1, V::Local(vec![1])), vec![]);
    assert_eq!(s.apply(2, V::Start), vec![]);
}

#[test]
fn stray_answers_are_ignored() {
    let mut s = live();
    assert_eq!(
        s.apply(
            0,
            V::Pushed {
                seq: 1,
                missing: None
            }
        ),
        vec![]
    );
    assert_eq!(s.apply(0, V::PushRefused(R::Rejoin)), vec![]);
    assert_eq!(s.apply(0, answer(9, 0, CollabAccess::Edit)), vec![]);
    assert_eq!(s.apply(0, V::JoinForbidden), vec![]);
    assert_eq!(s.apply(0, V::JoinFailed), vec![]);
    assert_eq!(s.apply(0, V::Start), vec![]);
}
