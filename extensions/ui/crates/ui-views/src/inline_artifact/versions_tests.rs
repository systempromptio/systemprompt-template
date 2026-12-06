//! The versions the head opens, and the write states said under them.
//!
//! One row per version, the current one and those never held drawn disabled,
//! the preview under its banner, and Back to latest; Saving and Saved, and a
//! stale write said with its version.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactIntent, ArtifactListItem, ArtifactProblem, Writing,
};
use systemprompt_ui_tour::probe::{find, has};

use super::edit_tests::{Rec, checklist, click, disabled, look, rec, run};
use super::fixture_tests::{SIZES, id};
use super::keys::{part_key, preview_key, restore_key, version_row_key};

fn three_versions(size: SizeClass) -> Rec {
    let mut r = rec(size, checklist());
    let renamed = ArtifactBody::List {
        items: vec![ArtifactListItem {
            title: "Draft v3".to_owned(),
            note: None,
            done: Some(false),
        }],
    };
    r.state.hold(id(), "Revenue".to_owned(), 3, renamed);
    r
}

#[test]
fn the_version_fact_is_a_button_that_opens_the_versions() {
    let mut rt = run(three_versions(SizeClass::Regular));
    let said = find(&rt, &part_key("art_1", "version"))
        .label
        .unwrap_or_default();
    assert!(said.contains('3'), "{said}");
    click(&mut rt, &part_key("art_1", "version"));
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::OpenVersions(_)))
    );
}

#[test]
fn each_version_has_a_row_and_unheld_or_current_rows_are_disabled() {
    for size in SIZES {
        let mut r = three_versions(size);
        look(&mut r, |l| l.versions_open = true);
        let rt = run(r);
        assert!(has(&rt, &part_key("art_1", "versions")), "{size:?}");
        for v in 1..=3 {
            assert!(has(&rt, &version_row_key("art_1", v)), "{size:?}: {v}");
            assert!(has(&rt, &preview_key("art_1", v)), "{size:?}: {v}");
            assert!(has(&rt, &restore_key("art_1", v)), "{size:?}: {v}");
        }
        assert!(
            disabled(&rt, &preview_key("art_1", 1)),
            "{size:?}: not held"
        );
        assert!(disabled(&rt, &restore_key("art_1", 3)), "{size:?}: current");
        assert!(!disabled(&rt, &restore_key("art_1", 2)), "{size:?}: held");
    }
}

#[test]
fn a_preview_draws_its_banner_and_back_to_latest_returns() {
    let mut r = three_versions(SizeClass::Regular);
    look(&mut r, |l| l.preview = Some(2));
    let mut rt = run(r);
    assert!(has(&rt, &part_key("art_1", "preview-banner")));
    click(&mut rt, &part_key("art_1", "back-to-latest"));
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::PreviewVersion { version: None, .. }))
    );
}

#[test]
fn saving_then_saved_are_said_in_the_facts() {
    let mut r = rec(SizeClass::Regular, checklist());
    look(&mut r, |l| {
        l.edit.writing = Some(Writing {
            base_version: 2,
            before: checklist(),
            sent: checklist(),
            notes: Vec::new(),
            landed: Vec::new(),
            landed_version: None,
            title: None,
        });
    });
    assert!(has(&run(r), &part_key("art_1", "saving")));
    let mut r = rec(SizeClass::Regular, checklist());
    look(&mut r, |l| l.edit.saved = true);
    assert!(has(&run(r), &part_key("art_1", "saved")));
}

#[test]
fn a_stale_write_is_said_with_the_version_now() {
    let mut r = rec(SizeClass::Regular, checklist());
    look(&mut r, |l| {
        l.edit.refused = Some(ArtifactProblem::Stale);
        l.edit.stale_at = Some(5);
    });
    let rt = run(r);
    let said = find(&rt, &part_key("art_1", "edit-problem"))
        .label
        .unwrap_or_default();
    assert!(said.contains('5'), "{said}");
    assert!(has(&rt, &part_key("art_1", "dismiss")));
}
