// The access panel's states: loading, offline, refused, failed with its
// retry, empty, a change being saved and one that failed, at every size
// class and in every language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::access::{AccessPhase, GrantLevel, KnowledgeAccessIntent};
use systemprompt_ui_views::transcript::RowRef;

use crate::knowledge_access_support::{host, panel, view};
use crate::work_support::{assert_labelled, click, find, has, run};

#[test]
fn knowledge_access_loading_shows_placeholders_only() {
    let mut p = panel(Locale::En, GrantLevel::Manage);
    p.phase = AccessPhase::Loading;
    let rt = run(host(p), view, false);
    assert!(has(&rt, "knowledge-access-loading"));
    assert!(!has(&rt, "knowledge-access-grants"));
}

#[test]
fn knowledge_access_offline_keeps_the_list_and_offers_no_change() {
    let mut p = panel(Locale::En, GrantLevel::Manage);
    p.phase = AccessPhase::Offline {
        saved: "10:42".to_owned(),
    };
    let rt = run(host(p), view, false);
    assert_labelled(&rt);
    assert!(has(&rt, "connection-strip"));
    assert!(has(&rt, "knowledge-access-grant-user-u-ana"));
    assert!(!has(&rt, "knowledge-access-add-row"));
    assert!(!has(&rt, "knowledge-access-read-only"));
}

#[test]
fn knowledge_access_a_refusal_says_who_can_see() {
    let mut p = panel(Locale::En, GrantLevel::Read);
    p.phase = AccessPhase::Refused;
    let rt = run(host(p), view, false);
    assert_eq!(
        find(&rt, "knowledge-access-refused").label.as_deref(),
        Some("You cannot see who has access")
    );
    assert!(!has(&rt, "knowledge-access-grants"));
}

#[test]
fn knowledge_access_a_failed_load_retries() {
    let mut p = panel(Locale::En, GrantLevel::Manage);
    p.phase = AccessPhase::Failed {
        cause: "The instance did not answer.".to_owned(),
    };
    let mut rt = run(host(p), view, false);
    click(&mut rt, "knowledge-access-retry");
    rt.update(|h, _| assert_eq!(h.intents, [KnowledgeAccessIntent::Retry]));
}

#[test]
fn knowledge_access_empty_says_so() {
    let mut p = panel(Locale::En, GrantLevel::Manage);
    p.grants.clear();
    let rt = run(host(p), view, false);
    assert!(has(&rt, "knowledge-access-empty"));
}

#[test]
fn knowledge_access_a_pending_change_and_a_failed_one_show() {
    let mut p = panel(Locale::En, GrantLevel::Manage);
    p.pending = vec![RowRef("user-u-ana".to_owned())];
    p.failure = Some("Refused by policy".to_owned());
    let mut rt = run(host(p), view, false);
    assert_eq!(
        find(&rt, "knowledge-access-pending-user-u-ana")
            .text
            .as_deref(),
        Some("Saving")
    );
    click(&mut rt, "knowledge-access-level-user-u-ana");
    rt.update(|h, _| assert!(h.intents.is_empty(), "a pending row waits"));
    assert_eq!(
        find(&rt, "knowledge-access-failed").label.as_deref(),
        Some("The change was not saved: Refused by policy")
    );
}

#[test]
fn knowledge_access_draws_at_every_size_and_in_every_language() {
    for size in [SizeClass::Compact, SizeClass::Regular, SizeClass::Wide] {
        for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
            let mut h = host(panel(locale, GrantLevel::Manage));
            h.size = size;
            let rt = run(h, view, true);
            assert_labelled(&rt);
            assert!(has(&rt, "knowledge-access-add-row"));
        }
    }
    let rt = run(host(panel(Locale::Fr, GrantLevel::Manage)), view, false);
    assert_eq!(
        find(&rt, "knowledge-access-badge-group-sales")
            .label
            .as_deref(),
        Some("Hérité")
    );
}
