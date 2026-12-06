// The share panel's reach outside the company: a typed address no one
// knows is offered as an invitation for 30 days, the invitation just made
// is sent from the person's own mail client as a mailto: to that one
// address, the person's own session is said, and the access history and
// Revoke all are drawn shut with their reason.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::share::mail::{invite_mail, mailto, plain_address};
use systemprompt_ui_views::drive::share::rules::INVITE_DAYS;
use systemprompt_ui_views::drive::share::{MadeInvite, PersonState, ShareIntent, ShareOffer};

use crate::drive_share_panel::{host, panel, view};
use crate::work_support::{click, find, has, run};

#[test]
fn a_mailto_goes_to_one_plain_address_with_the_message_encoded() {
    let url = mailto(
        "guest@example.com",
        "Q3 report en Governance",
        "Hola:\n\nTe comparto «Q3 report» en Governance:\nhttps://governance.fake/s/abc_DEF-123\n",
    );
    assert_eq!(
        url.as_deref(),
        Some(
            "mailto:guest@example.com?subject=Q3%20report%20en%20Governance&body=Hola%3A%0D%0A%0D%0ATe%20comparto%20%C2%ABQ3%20report%C2%BB%20en%20Governance%3A%0D%0Ahttps%3A%2F%2Fgovernance.fake%2Fs%2Fabc_DEF-123%0D%0A"
        )
    );
    let held = mailto("guest@example.com", "a&cc=spy@evil.example", "b?bcc=x#y");
    assert_eq!(
        held.as_deref(),
        Some("mailto:guest@example.com?subject=a%26cc%3Dspy%40evil.example&body=b%3Fbcc%3Dx%23y")
    );
    for to in [
        "javascript:alert(1)",
        "guest@example.com?bcc=spy@evil.example",
        "guest@example.com,spy@evil.example",
        "guest@example.com\r\nBcc: spy@evil.example",
        "Guest <guest@example.com>",
        "guest%40example.com",
        "nobody",
        "a@localhost",
        "",
    ] {
        assert!(!plain_address(to), "{to}");
        assert!(mailto(to, "s", "b").is_none(), "{to}");
    }
    assert!(mailto("guest@example.com", "s", &"x".repeat(5000)).is_none());
    assert!(mailto("guest@example.com", &"x".repeat(400), "b").is_none());
}

#[test]
fn the_invitation_message_carries_the_document_and_its_link() {
    let made = MadeInvite {
        email: "guest@outside.org".to_owned(),
        url: "https://demo.systemprompt.io/s/tok".to_owned(),
    };
    let url = invite_mail(Locale::En, "Plan", &made).unwrap_or_default();
    assert!(
        url.starts_with("mailto:guest@outside.org?subject=Plan%2C%20shared%20with%20you&body=")
    );
    assert!(url.contains("https%3A%2F%2Fdemo.systemprompt.io%2Fs%2Ftok"));
}

#[test]
fn a_typed_address_no_one_knows_is_offered_as_an_invitation_for_thirty_days() {
    assert_eq!(INVITE_DAYS, 30);
    let mut h = host(panel(Locale::En));
    h.invite.edit = TextEdit::new("Guest@Outside.org");
    let mut rt = run(h, view, false);
    assert_eq!(
        find(&rt, "share-outside").label.as_deref(),
        Some("guest@outside.org is not in the company yet: invite them to view, for 30 days.")
    );
    click(&mut rt, "share-outside-send");
    rt.update(|h, _| assert_eq!(h.intents, [ShareIntent::InviteEmail]));
    let mut name = host(panel(Locale::En));
    name.invite.edit = TextEdit::new("Ana");
    assert!(!has(&run(name, view, false), "share-outside"));
    let mut shut = panel(Locale::En);
    shut.offer = ShareOffer::SignIn;
    let mut h = host(shut);
    h.invite.edit = TextEdit::new("guest@outside.org");
    assert!(!has(&run(h, view, false), "share-outside"));
}

#[test]
fn the_invitation_made_is_sent_by_mail_copied_or_put_away() {
    let mut p = panel(Locale::En);
    p.made_invite = Some(MadeInvite {
        email: "guest@outside.org".to_owned(),
        url: "https://demo.systemprompt.io/s/tok".to_owned(),
    });
    let mut rt = run(host(p), view, false);
    assert_eq!(
        find(&rt, "share-invite-made").label.as_deref(),
        Some("Invitation for guest@outside.org")
    );
    click(&mut rt, "share-invite-mail");
    click(&mut rt, "share-invite-copy");
    click(&mut rt, "share-invite-hide");
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [
                ShareIntent::MailInvite,
                ShareIntent::CopyInvite,
                ShareIntent::HideInvite
            ]
        );
    });
}

#[test]
fn the_person_session_is_said_in_each_of_its_states() {
    for (state, words) in [
        (
            PersonState::Unavailable,
            "This instance gives no session of your own here, so changes go as the app.",
        ),
        (
            PersonState::Ended,
            "Your own session has ended: sign in as yourself to share.",
        ),
        (PersonState::On, "Signed in as yourself."),
        (PersonState::Renewing, "Renewing your own session."),
    ] {
        let mut p = panel(Locale::En);
        p.person = state;
        let rt = run(host(p), view, false);
        assert_eq!(find(&rt, "share-person-state").text.as_deref(), Some(words));
    }
}

#[test]
fn access_history_and_revoke_all_are_drawn_shut_with_the_reason() {
    let rt = run(host(panel(Locale::En)), view, false);
    assert!(
        has(&rt, "share-history"),
        "the history control is not hidden"
    );
    assert!(
        has(&rt, "share-revoke-all"),
        "the owner's Revoke all is not hidden"
    );
    assert_eq!(
        find(&rt, "share-owner-withheld").text.as_deref(),
        Some("Access history and Revoke all are not available in this app yet: use Governance.")
    );
    let mut other = panel(Locale::En);
    other.mine = false;
    let rt = run(host(other), view, false);
    assert!(has(&rt, "share-history"));
    assert!(!has(&rt, "share-revoke-all"), "Revoke all is the owner's");
}
