//! The kept and live parts of an inline artifact: Keep, Pin and Open in
//! Drive always drawn and disabled until kept, the freshness badge for each
//! state, the one live line in its order, action buttons waiting while one
//! is asked, and Edit disabled on a bound artifact.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_sections::artifact::{
    ActionKind, ArtifactIntent, ArtifactLook, Consent, Declared, Freshness, KeepPhase, KeptRef,
    LiveAction, LiveRefusal, LiveSource, Stamp,
};

use super::edit_tests::{Rec, click, disabled, look, rec, run};
use super::fixture_tests::{SIZES, table};
use super::keys::{kept_key, part_key};

const BASE: &str = "art_1";

fn kept() -> KeepPhase {
    KeepPhase::Kept(KeptRef {
        document: "doc_1".to_owned(),
        revision: Some("rev_1".to_owned()),
        folder: None,
    })
}

fn source(declared: Declared) -> LiveSource {
    LiveSource {
        server: "systemprompt".to_owned(),
        server_name: "systemprompt.io".to_owned(),
        tools: vec!["crm_search_deals".to_owned(), "crm_get_deal".to_owned()],
        declared,
    }
}

fn bound(size: SizeClass, f: impl FnOnce(&mut ArtifactLook)) -> Rec {
    let mut r = rec(size, table());
    look(&mut r, |l| {
        l.kept.phase = kept();
        l.kept.live.source = Some(source(Declared::Confirmed));
        l.kept.live.consent = Consent::Granted;
        f(l);
    });
    r
}

fn text_of(rt: &systemprompt_ui_components::theme::rune::Runtime<Rec>, key: &str) -> String {
    let info = systemprompt_ui_tour::probe::find(rt, key);
    info.label.or(info.text).unwrap_or_default()
}

#[test]
fn kept_controls_are_drawn_and_disabled_until_kept() {
    for size in SIZES {
        let rt = run(rec(size, table()));
        for part in ["keep", "pin", "open-in-drive"] {
            assert!(
                systemprompt_ui_tour::probe::has(&rt, &kept_key(BASE, part)),
                "{part} {size:?}"
            );
        }
        assert!(!disabled(&rt, &kept_key(BASE, "keep")), "{size:?}");
        assert!(disabled(&rt, &kept_key(BASE, "pin")), "{size:?}");
        assert!(disabled(&rt, &kept_key(BASE, "open-in-drive")), "{size:?}");
    }
}

#[test]
fn keep_sends_keep_and_kept_enables_pin() {
    let mut rt = run(rec(SizeClass::Regular, table()));
    click(&mut rt, &kept_key(BASE, "keep"));
    rt.update(|r, _| {
        assert!(
            r.sent
                .contains(&ArtifactIntent::Keep(super::fixture_tests::id()))
        );
    });
    let rt = run(bound(SizeClass::Regular, |_| {}));
    assert!(!disabled(&rt, &kept_key(BASE, "pin")));
    assert!(!disabled(&rt, &kept_key(BASE, "open-in-drive")));
}

#[test]
fn the_badge_follows_freshness() {
    let cases = [
        (Freshness::Never, false),
        (Freshness::Fresh, false),
        (Freshness::Stale, false),
        (Freshness::Refreshing, true),
        (Freshness::Failed, false),
    ];
    for (fresh, waits) in cases {
        let rt = run(bound(SizeClass::Regular, |l| {
            l.kept.live.fresh = fresh;
            l.kept.live.stamp = Some(Stamp {
                at_ms: 0,
                shown: "09:26".to_owned(),
            });
            if fresh == Freshness::Failed {
                l.kept.live.refused = Some(LiveRefusal::Unavailable);
            }
        }));
        let badge = kept_key(BASE, "freshness");
        assert!(systemprompt_ui_tour::probe::has(&rt, &badge), "{fresh:?}");
        assert_eq!(
            disabled(&rt, &format!("{badge}-refresh")),
            waits,
            "{fresh:?}"
        );
        let failed = systemprompt_ui_tour::probe::has(&rt, &format!("{badge}-reason"));
        assert_eq!(failed, fresh == Freshness::Failed, "{fresh:?}");
    }
}

#[test]
fn no_badge_without_a_source_and_withheld_without_a_document() {
    let rt = run(rec(SizeClass::Regular, table()));
    assert!(!systemprompt_ui_tour::probe::has(
        &rt,
        &kept_key(BASE, "freshness")
    ));
    let rt = run(bound(SizeClass::Regular, |l| {
        l.kept.phase = KeepPhase::Unkept;
    }));
    assert!(disabled(
        &rt,
        &format!("{}-refresh", kept_key(BASE, "freshness"))
    ));
}

#[test]
fn the_live_line_keeps_its_order() {
    let proposed = run(bound(SizeClass::Regular, |l| {
        l.kept.live.source = Some(source(Declared::Proposed));
        l.kept.live.consent = Consent::Asking;
        l.kept.live.refused = Some(LiveRefusal::ToolError);
    }));
    assert!(systemprompt_ui_tour::probe::has(
        &proposed,
        &kept_key(BASE, "declare-allow")
    ));
    assert!(!systemprompt_ui_tour::probe::has(
        &proposed,
        &kept_key(BASE, "connector-allow")
    ));
    let asking = run(bound(SizeClass::Regular, |l| {
        l.kept.live.consent = Consent::Asking;
        l.kept.live.refused = Some(LiveRefusal::ToolError);
    }));
    assert!(systemprompt_ui_tour::probe::has(
        &asking,
        &kept_key(BASE, "connector-allow")
    ));
    assert!(!systemprompt_ui_tour::probe::has(
        &asking,
        &kept_key(BASE, "live-problem")
    ));
    let refused = run(bound(SizeClass::Regular, |l| {
        l.kept.live.refused = Some(LiveRefusal::NotConnected);
        l.kept.live.missing = vec!["owner".to_owned()];
    }));
    let said = text_of(&refused, &kept_key(BASE, "live-problem"));
    assert!(said.contains("systemprompt.io"), "{said}");
    let missing = run(bound(SizeClass::Regular, |l| {
        l.kept.live.missing = vec!["owner".to_owned()];
    }));
    assert!(systemprompt_ui_tour::probe::has(
        &missing,
        &kept_key(BASE, "live-line")
    ));
}

#[test]
fn actions_wait_while_one_is_asked() {
    let action = |id: &str| LiveAction {
        id: id.to_owned(),
        label: format!("Run {id}"),
        kind: ActionKind::Prompt {
            text: "Summarise".to_owned(),
        },
    };
    let free = run(bound(SizeClass::Regular, |l| {
        l.kept.live.actions = vec![action("a"), action("b")];
    }));
    assert!(!disabled(&free, &kept_key(BASE, "action-a")));
    let asking = run(bound(SizeClass::Regular, |l| {
        l.kept.live.actions = vec![action("a"), action("b")];
        l.kept.live.asking = Some("a".to_owned());
    }));
    assert!(disabled(&asking, &kept_key(BASE, "action-a")));
    assert!(disabled(&asking, &kept_key(BASE, "action-b")));
}

#[test]
fn edit_is_disabled_on_a_bound_artifact() {
    for size in SIZES {
        let rt = run(bound(size, |_| {}));
        assert!(disabled(&rt, &part_key(BASE, "edit")), "{size:?}");
    }
}
