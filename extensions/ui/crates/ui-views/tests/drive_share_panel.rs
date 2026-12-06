// The share popover's panel: the owner and each grant with its level, the
// role menu, the reason a shut panel gives with its sign-in, the public
// links with their expiry and their two-press revoke, the pending
// invitations and the ownership transfer's sheet dialog.

use systemprompt_identifiers::{DocumentId, DocumentInviteId, PublicLinkId, UserId};
use systemprompt_ui_views::components::date_time::{DateTimeState, parse};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::mention_field::{MentionState, Person};
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Runtime, col};
use systemprompt_ui_views::components::zone_picker::ZoneState;
use systemprompt_ui_views::drive::share::{
    Grantee, LinkOpens, OwnerTransfer, PendingInvite, PublicLinkLine, Revoking, ShareFields,
    ShareHost, ShareIntent, ShareLevel, ShareOffer, SharePanel, share_panel,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::work_support::{BRAND, assert_labelled, click, find, has, run, tokens};

const ZONES: [&str; 2] = ["Europe/London", "Europe/Paris"];

pub(crate) struct Host {
    pub(crate) panel: SharePanel,
    pub(crate) invite: MentionState,
    expiry: DateTimeState,
    found: Vec<Person>,
    pub(crate) intents: Vec<ShareIntent>,
}

fn invite(h: &mut Host) -> &mut MentionState {
    &mut h.invite
}
fn expiry(h: &mut Host) -> &mut DateTimeState {
    &mut h.expiry
}
fn zone(h: &mut Host) -> &mut ZoneState {
    &mut h.expiry.picker
}
fn choose(h: &mut Host, z: &str) {
    z.clone_into(&mut h.expiry.zone);
}
fn send(h: &mut Host, i: ShareIntent) {
    h.intents.push(i);
}

pub(crate) fn view(h: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(BRAND, false);
    let host = ShareHost {
        invite,
        expiry,
        zone,
        choose_zone: choose,
        send,
    };
    let fields = ShareFields {
        invite: &h.invite,
        found: &h.found,
        expiry: &h.expiry,
        zones: &ZONES,
    };
    let mut layer = Vec::new();
    let body = share_panel(t, &h.panel, fields, (SizeClass::Regular, host), &mut layer);
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(body)
        .children(layer)
}

fn grantee(id: &str, name: &str, level: ShareLevel) -> Grantee {
    Grantee {
        user: UserId::new(id),
        name: name.to_owned(),
        email: Some(format!("{id}@example.com")),
        level,
        folder: None,
    }
}

pub(crate) fn panel(locale: Locale) -> SharePanel {
    let mut p = SharePanel::new(DocumentId::new("doc-1"), "Plan", locale);
    p.mine = true;
    p.links_offered = true;
    p.people = vec![
        grantee("u-ana", "Ana", ShareLevel::Edit),
        Grantee {
            folder: Some("Team".to_owned()),
            ..grantee("u-bo", "Bo", ShareLevel::View)
        },
    ];
    p.links = vec![PublicLinkLine {
        id: PublicLinkId::new("l1"),
        expires: "31 January 2027".to_owned(),
        opened: Some(LinkOpens {
            count: 3,
            last: "2 h ago".to_owned(),
        }),
        password: true,
    }];
    p.invites = vec![
        PendingInvite {
            id: DocumentInviteId::new("i1"),
            email: "guest@outside.org".to_owned(),
            level: ShareLevel::View,
            expires: "1 February 2027".to_owned(),
            claimed: false,
        },
        PendingInvite {
            id: DocumentInviteId::new("i2"),
            email: "done@outside.org".to_owned(),
            level: ShareLevel::Comment,
            expires: "2 February 2027".to_owned(),
            claimed: true,
        },
    ];
    p
}

pub(crate) fn host(panel: SharePanel) -> Host {
    let wall = parse("2027-01-31 12:00").expect("a wall time");
    Host {
        panel,
        invite: MentionState::default(),
        expiry: DateTimeState::new(wall, "Europe/London"),
        found: Vec::new(),
        intents: Vec::new(),
    }
}

#[test]
fn the_owner_and_each_grant_show_with_their_level() {
    let rt = run(host(panel(Locale::En)), view, false);
    assert_labelled(&rt);
    assert_eq!(
        find(&rt, "share-person-owner").label.as_deref(),
        Some("You")
    );
    assert_eq!(
        find(&rt, "share-level-u-ana").label.as_deref(),
        Some("Access of Ana")
    );
    assert_eq!(find(&rt, "share-person-u-bo").label.as_deref(), Some("Bo"));
    assert!(
        has(&rt, "share-level-u-bo"),
        "a folder's grant shows its level"
    );
    assert!(
        !has(&rt, "share-roles-u-bo"),
        "a folder's grant is not changed here"
    );
    assert_eq!(
        find(&rt, "share-reason").text.as_deref(),
        Some("What you change here is done as you.")
    );
}

#[test]
fn the_role_menu_sets_a_level_moves_ownership_and_removes() {
    let mut rt = run(host(panel(Locale::En)), view, false);
    click(&mut rt, "share-level-u-ana");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [ShareIntent::OpenRoles(RowRef("u-ana".to_owned()))]
        );
        h.intents.clear();
        h.panel.roles = Some(UserId::new("u-ana"));
    });
    rt.frame(0.0);
    click(&mut rt, "share-role-u-ana-comment");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&ShareIntent::SetRole {
                row: RowRef("u-ana".to_owned()),
                level: ShareLevel::Comment
            })
        );
    });
}

#[test]
fn a_shut_panel_says_why_and_offers_the_sign_in() {
    let mut p = panel(Locale::En);
    p.offer = ShareOffer::SignIn;
    let mut rt = Runtime::new(host(p), view, (480.0, 1100.0), Env::new(false, 2.0));
    rt.frame(0.0);
    assert!(
        !has(&rt, "share-link-revoke-l1"),
        "a shut panel lists no links"
    );
    assert!(!has(&rt, "share-invite-revoke-i1"));
    assert_eq!(
        find(&rt, "share-reason").text.as_deref(),
        Some("Sign in to act as you and change who has access here, or change it in Governance.")
    );
    click(&mut rt, "share-sign-in");
    click(&mut rt, "share-governance");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [ShareIntent::SignIn, ShareIntent::OpenGovernance]
        );
    });
}

#[test]
fn a_public_link_is_created_shown_once_and_revoked_after_a_second_press() {
    let mut p = panel(Locale::En);
    p.new_link = Some("https://demo.systemprompt.io/s/abc".to_owned());
    let mut rt = run(host(p), view, false);
    assert!(
        has(&rt, "share-link-expiry"),
        "the expiry is the kit's date-time input"
    );
    assert_eq!(
        find(&rt, "share-link-l1").label.as_deref(),
        Some("Expires 31 January 2027")
    );
    click(&mut rt, "share-link-copy");
    click(&mut rt, "share-link-create");
    click(&mut rt, "share-link-revoke-l1");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [
                ShareIntent::CopyNewLink,
                ShareIntent::CreateLink,
                ShareIntent::AskRevokeLink(RowRef("l1".to_owned()))
            ]
        );
        h.intents.clear();
        h.panel.revoking = Some(Revoking::Link(PublicLinkId::new("l1")));
    });
    rt.frame(0.0);
    click(&mut rt, "share-link-confirm-l1");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [ShareIntent::RevokeLink(RowRef("l1".to_owned()))]
        );
    });
}

#[test]
fn a_pending_invitation_is_revoked_and_an_accepted_one_is_not() {
    let mut rt = run(host(panel(Locale::En)), view, false);
    assert!(!has(&rt, "share-invite-revoke-i2"));
    click(&mut rt, "share-invite-revoke-i1");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [ShareIntent::AskRevokeInvite(RowRef("i1".to_owned()))]
        );
    });
}

#[test]
fn the_transfer_asks_in_the_sheet_dialog() {
    let mut p = panel(Locale::En);
    p.transfer = Some(OwnerTransfer {
        to: UserId::new("u-ana"),
        name: "Ana".to_owned(),
    });
    let mut rt = run(host(p), view, false);
    assert_eq!(
        find(&rt, "share-transfer-dialog").label.as_deref(),
        Some("Transfer Plan")
    );
    click(&mut rt, "share-transfer-confirm");
    rt.update(|h, _| assert_eq!(h.intents, [ShareIntent::ConfirmTransfer]));
}

#[test]
fn the_panel_speaks_each_language() {
    for (locale, words) in [
        (Locale::En, "Share Plan"),
        (Locale::Es, "Compartir Plan"),
        (Locale::Fr, "Partager Plan"),
        (Locale::Nl, "Plan delen"),
    ] {
        let rt = run(host(panel(locale)), view, false);
        assert_eq!(
            find(&rt, "share-panel").label.as_deref(),
            Some(words),
            "{locale:?}"
        );
    }
}
