// The agent's share card in the composer's place: what it would share and
// with whom, Allow, the role menu, Reject and the reason it can carry, and
// the sign-in once the person's session has ended.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::docks::share_card::share_card;
use systemprompt_ui_views::drive::share::{
    ShareCard, ShareCardHost, ShareCardIntent, ShareCardKind, ShareLevel,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::work_support::{BRAND, assert_labelled, click, find, has, run, tokens};

struct Host {
    card: ShareCard,
    intents: Vec<ShareCardIntent>,
}

fn reason(h: &mut Host) -> &mut TextEdit {
    &mut h.card.reason
}
fn send(h: &mut Host, i: ShareCardIntent) {
    h.intents.push(i);
}

fn view(h: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(BRAND, false);
    let mut layer = Vec::new();
    let body = share_card(
        t,
        &h.card,
        (SizeClass::Regular, ShareCardHost { reason, send }),
        &mut layer,
    );
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(body)
        .children(layer)
}

fn call() -> RowRef {
    RowRef("call-7".to_owned())
}

fn card(locale: Locale) -> Host {
    Host {
        card: ShareCard {
            call: call(),
            kind: ShareCardKind::Grant,
            target: Some("Plan".to_owned()),
            subject: Some("Ana".to_owned()),
            level: Some(ShareLevel::Edit),
            note: Some("for the review".to_owned()),
            ended: false,
            roles_open: false,
            reasoning: false,
            reason: TextEdit::default(),
            busy: false,
            error: None,
            locale,
        },
        intents: Vec::new(),
    }
}

#[test]
fn the_card_says_what_would_be_shared_and_allows_it() {
    let mut rt = run(card(Locale::En), view, false);
    assert_labelled(&rt);
    assert_eq!(
        find(&rt, "share-card-said").text.as_deref(),
        Some("Share Plan with Ana, Edit")
    );
    assert_eq!(
        find(&rt, "share-card-note").text.as_deref(),
        Some("Note: for the review")
    );
    click(&mut rt, "share-card-approve");
    click(&mut rt, "share-card-deny");
    click(&mut rt, "share-card-role");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [
                ShareCardIntent::Approve(call()),
                ShareCardIntent::deny(call()),
                ShareCardIntent::OpenRoles(call())
            ]
        );
    });
}

#[test]
fn the_role_menu_changes_the_level_asked_for() {
    let mut host = card(Locale::En);
    host.card.roles_open = true;
    let mut rt = run(host, view, false);
    click(&mut rt, "share-card-role-comment");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&ShareCardIntent::SetRole {
                row: call(),
                level: ShareLevel::Comment
            })
        );
    });
}

#[test]
fn a_reject_carries_the_reason_typed() {
    let mut host = card(Locale::En);
    host.card.reasoning = true;
    host.card.reason = TextEdit::new("only view, please");
    let mut rt = run(host, view, false);
    assert!(
        !has(&rt, "share-card-approve"),
        "the reason stage holds no Allow"
    );
    click(&mut rt, "share-card-reason-send");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [ShareCardIntent::Deny {
                row: call(),
                reason: Some("only view, please".to_owned())
            }]
        );
    });
}

#[test]
fn an_ended_session_offers_the_sign_in_instead_of_allow() {
    let mut host = card(Locale::Fr);
    host.card.ended = true;
    let rt = run(host, view, false);
    assert!(!has(&rt, "share-card-approve"));
    assert_eq!(
        find(&rt, "share-card-sign-in").label.as_deref(),
        Some("Se reconnecter")
    );
}
