// The sidebar foot's status pill: each priority case in DynWork's order and
// the compact label read from an update's progress line.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::status_pill::{
    PillAction, PillInputs, PillKind, PillTone, UpdateItem, compact, status_pill,
};

const L: Locale = Locale::En;

#[test]
fn status_pill_an_account_in_trouble_wins() {
    for tone in [PillTone::Danger, PillTone::Warning] {
        let inputs = PillInputs {
            account: Some((tone, "Sign in again")),
            update: Some(UpdateItem::Staged {
                busy: false,
                runnable: true,
            }),
            signed_in: true,
            healthy: true,
        };
        let pill = status_pill(&inputs, L).expect("a pill");
        assert_eq!((pill.kind, pill.tone), (PillKind::Account, tone));
        assert_eq!(pill.label, "Sign in again");
    }
}

#[test]
fn status_pill_a_quiet_account_does_not_take_the_pill() {
    let inputs = PillInputs {
        account: Some((PillTone::Neutral, "Ed")),
        signed_in: true,
        ..PillInputs::default()
    };
    assert_eq!(
        status_pill(&inputs, L).map(|p| p.kind),
        Some(PillKind::Connected)
    );
}

#[test]
fn status_pill_a_staged_update_installs_on_press() {
    let staged = |busy, runnable| PillInputs {
        update: Some(UpdateItem::Staged { busy, runnable }),
        signed_in: true,
        ..PillInputs::default()
    };
    let pill = status_pill(&staged(false, true), L).expect("a pill");
    assert_eq!(pill.kind, PillKind::Install);
    assert_eq!(pill.action, Some(PillAction::Install));
    for inputs in [staged(true, true), staged(false, false)] {
        assert_eq!(
            status_pill(&inputs, L).map(|p| p.kind),
            Some(PillKind::Connected)
        );
    }
}

#[test]
fn status_pill_a_download_is_busy_with_no_action() {
    let inputs = PillInputs {
        update: Some(UpdateItem::Downloading {
            label: "Downloading 1.4.0 · 42%",
        }),
        ..PillInputs::default()
    };
    let pill = status_pill(&inputs, L).expect("a pill");
    assert_eq!(pill.kind, PillKind::Downloading);
    assert!(pill.busy);
    assert_eq!(pill.action, None);
    assert_eq!(pill.compact.as_deref(), Some("1.4.0 · 42%"));
}

#[test]
fn status_pill_signed_in_is_connected_else_nothing() {
    let on = |healthy| PillInputs {
        signed_in: true,
        healthy,
        ..PillInputs::default()
    };
    assert_eq!(
        status_pill(&on(true), L).map(|p| p.tone),
        Some(PillTone::Success)
    );
    assert_eq!(
        status_pill(&on(false), L).map(|p| p.tone),
        Some(PillTone::Neutral)
    );
    assert_eq!(status_pill(&PillInputs::default(), L), None);
}

#[test]
fn status_pill_compact_reads_the_version_and_percent() {
    let cases = [
        ("Downloading 1.4.0 · 42%", Some("1.4.0 · 42%")),
        ("v2.10.3-beta.1·7 %", Some("2.10.3-beta.1 · 7 %")),
        ("Update 0.9.12 ready", Some("0.9.12")),
        ("1.4.0 · soon", Some("1.4.0")),
        ("Version 3 only", None),
        ("", None),
    ];
    for (label, want) in cases {
        assert_eq!(compact(label).as_deref(), want, "{label}");
    }
}
