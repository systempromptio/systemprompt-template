// An artifact's action held in the composer's place, outside the block: it
// ranks with the approvals, Enter never allows it (on the region or on the
// Allow button), Escape declines it, its first answer is Don't allow,
// Approve draws it sending and Deny takes it away.

use systemprompt_ui_views::components::theme::rune::{Key, Runtime};
use systemprompt_ui_views::docks::{
    DOCK_FOCUS, DockIntent, PendingArtifactAction, Rank, artifact_action_allow_key,
    artifact_action_deny_key,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::dp::{BRAND, DESKTOP, DpHost, PHONE, apply_d, focused, has, press, run_at, settle};

const CALL: &str = "artifact:art_1:close";

fn action() -> PendingArtifactAction {
    PendingArtifactAction {
        call: CALL.to_owned(),
        artifact: RowRef("art_1".to_owned()),
        action: "close".to_owned(),
        artifact_title: "Q1 renewals".to_owned(),
        label: "Close the deal".to_owned(),
        server: "systemprompt".to_owned(),
        server_name: "systemprompt.io".to_owned(),
        tool: "crm_update_deal".to_owned(),
        summary: vec![("deal".to_owned(), "Acme".to_owned())],
        input: r#"{"deal":"Acme"}"#.to_owned(),
        connector: false,
        sending: false,
        refused: None,
    }
}

fn held(size: (f32, f32)) -> Runtime<DpHost> {
    let mut host = DpHost::new(BRAND, false, size);
    host.dock.push_artifact_action(action());
    let mut rt = run_at(host, size);
    settle(&mut rt);
    rt
}

fn sending(rt: &mut Runtime<DpHost>) -> Option<bool> {
    let mut out = None;
    rt.update(|h, _| out = h.dock.artifact_action(CALL).map(|a| a.sending));
    out
}

#[test]
fn it_ranks_with_the_approvals() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_artifact_action(action());
    assert_eq!(
        host.dock
            .head()
            .map(systemprompt_ui_views::docks::DockRequest::rank),
        Some(Rank::Approval)
    );
}

#[test]
fn enter_on_the_region_never_allows() {
    for size in [PHONE, DESKTOP] {
        let mut rt = held(size);
        rt.update(|_, tx| tx.focus(DOCK_FOCUS, true));
        settle(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(sending(&mut rt), Some(false));
        rt.update(|h, _| assert!(h.d_intents.is_empty(), "{:?}", h.d_intents));
    }
}

#[test]
fn enter_on_allow_never_allows() {
    let mut rt = held(DESKTOP);
    rt.update(|_, tx| tx.focus(artifact_action_allow_key(CALL), true));
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(sending(&mut rt), Some(false));
}

#[test]
fn escape_declines() {
    let mut rt = held(DESKTOP);
    rt.update(|_, tx| tx.focus(DOCK_FOCUS, true));
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    rt.update(|h, _| assert!(h.dock.artifact_action(CALL).is_none()));
}

#[test]
fn the_first_answer_is_dont_allow() {
    let mut rt = held(DESKTOP);
    assert!(has(&rt, &artifact_action_deny_key(CALL)));
    assert!(has(&rt, &artifact_action_allow_key(CALL)));
    rt.update(|_, tx| tx.focus(artifact_action_deny_key(CALL), true));
    settle(&mut rt);
    assert_eq!(focused(&rt), Some(artifact_action_deny_key(CALL)));
    let deny = rt
        .find(&artifact_action_deny_key(CALL))
        .expect("deny laid out");
    let allow = rt
        .find(&artifact_action_allow_key(CALL))
        .expect("allow laid out");
    assert!(
        deny.0 < allow.0 || deny.1 < allow.1,
        "Don't allow comes first"
    );
}

#[test]
fn approve_draws_it_sending_and_deny_takes_it_away() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_artifact_action(action());
    apply_d(&mut host, DockIntent::Approve(RowRef(CALL.to_owned())));
    assert_eq!(
        host.dock.artifact_action(CALL).map(|a| a.sending),
        Some(true)
    );
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_artifact_action(action());
    apply_d(&mut host, DockIntent::deny(RowRef(CALL.to_owned())));
    assert!(host.dock.artifact_action(CALL).is_none());
}
