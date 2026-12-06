// The awareness roster and the caret throttle, as the web workspace's
// awareness.js: peers keyed by person and agent, this user's own caret never
// drawn, a minute of silence expires a peer, and a move posts at once when
// the last post is 100 ms old and always once more 180 ms after the last move.
// Remote carets resolve to offsets of one block's text.

use systemprompt_drive::collab::session::PresenceMode;
use systemprompt_identifiers::{DocumentNodeId, UserId};
use systemprompt_models::documents::AwarenessCursor;
use systemprompt_ui_views::editor::collab::{
    CollabPeer, CollabPeerKey, CollabPeerState, CollabRoster, CollabThrottle, STALE_MS,
    THROTTLE_MS, TRAILING_MS, remote_marks,
};

fn key(user: &str, agent: Option<&str>) -> CollabPeerKey {
    CollabPeerKey {
        user: UserId::new(user),
        agent: agent.map(str::to_owned),
    }
}

fn block(id: &str) -> DocumentNodeId {
    DocumentNodeId::new(id)
}

fn state(name: &str, at: Option<(&str, &str, &str)>) -> CollabPeerState {
    CollabPeerState {
        name: name.to_owned(),
        mode: PresenceMode::Editing,
        cursor: at.map(|(b, anchor, head)| AwarenessCursor {
            block: block(b),
            anchor: anchor.to_owned(),
            head: head.to_owned(),
        }),
    }
}

#[test]
fn this_user_is_not_drawn_but_their_agent_is() {
    let mut roster = CollabRoster::new(UserId::new("me"));
    roster.receive(0, key("me", None), state("Me", None));
    roster.receive(0, key("me", Some("claude")), state("Claude", None));
    roster.receive(0, key("ana", None), state("Ana", None));
    let rows: Vec<String> = roster.visible(0).iter().map(|p| p.key.row()).collect();
    assert_eq!(rows, vec!["me|claude".to_owned(), "ana".to_owned()]);
    assert!(roster.peer("me|claude").is_some_and(CollabPeer::is_agent));
}

#[test]
fn a_new_state_replaces_the_old_and_refreshes_its_time() {
    let mut roster = CollabRoster::new(UserId::new("me"));
    roster.receive(0, key("ana", None), state("Ana", None));
    roster.receive(
        50_000,
        key("ana", None),
        state("Ana B", Some(("b1", "x", "x"))),
    );
    let seen = roster.visible(50_000 + STALE_MS);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].state.name, "Ana B");
}

#[test]
fn a_minute_of_silence_hides_then_expires_a_peer() {
    let mut roster = CollabRoster::new(UserId::new("me"));
    roster.receive(0, key("ana", None), state("Ana", None));
    assert_eq!(roster.visible(STALE_MS).len(), 1);
    assert_eq!(roster.visible(STALE_MS + 1).len(), 0);
    assert!(!roster.expire(STALE_MS));
    assert!(roster.expire(STALE_MS + 1));
    assert!(roster.peer("ana").is_none());
}

#[test]
fn a_move_posts_at_once_then_throttles_and_always_trails() {
    let mut t = CollabThrottle::default();
    assert_eq!(t.moved(0), (true, TRAILING_MS));
    assert_eq!(
        t.moved(THROTTLE_MS - 1),
        (false, THROTTLE_MS - 1 + TRAILING_MS)
    );
    assert!(
        !t.due(TRAILING_MS),
        "the trailing post moved with the last move"
    );
    assert!(t.due(THROTTLE_MS - 1 + TRAILING_MS));
    assert!(!t.due(10_000), "it fires once");
    assert!(t.moved(10_000).0);
}

#[test]
fn remote_marks_resolve_carets_and_selections_in_one_block() {
    let mut roster = CollabRoster::new(UserId::new("me"));
    roster.receive(0, key("ana", None), state("Ana", Some(("b1", "c2", "c5"))));
    roster.receive(0, key("bo", None), state("Bo", Some(("b1", "c9", "c9"))));
    roster.receive(0, key("cy", None), state("Cy", Some(("b2", "c1", "c1"))));
    roster.receive(
        0,
        key("di", None),
        state("Di", Some(("b1", "lost", "lost"))),
    );
    roster.receive(
        0,
        key("ed", Some("agent")),
        state("Ed's agent", Some(("b1", "c5", "c2"))),
    );
    roster.receive(0, key("fy", None), state("Fy", None));
    let peers = roster.visible(0);
    let resolve = |token: &str| token.strip_prefix('c').and_then(|n| n.parse().ok());
    let marks = remote_marks(&peers, &block("b1"), 7, resolve);
    let got: Vec<(String, usize, Option<std::ops::Range<usize>>, &str)> = marks
        .iter()
        .map(|m| (m.name.clone(), m.caret, m.selection.clone(), m.tint_id()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("Ana".to_owned(), 5, Some(2..5), "ana"),
            ("Bo".to_owned(), 7, None, "bo"),
            ("Ed's agent".to_owned(), 2, Some(2..5), "agent"),
        ]
    );
}
