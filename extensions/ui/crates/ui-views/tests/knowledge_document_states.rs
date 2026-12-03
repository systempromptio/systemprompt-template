// The knowledge document page in every load state, mode and size, its
// revision and properties in words, the edit's save, conflict and discard
// states, and its intent table.

use systemprompt_ui_views::components::locale::{Elapsed, Locale};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::document::{
    DocumentRevision, DocumentSave, KNOWLEDGE_BODY_KEY, KNOWLEDGE_CONFLICT_KEY,
    KNOWLEDGE_DISCARD_KEY, KNOWLEDGE_DOCUMENT_KEY, KNOWLEDGE_EDITOR_KEY, KNOWLEDGE_FILES_KEY,
    KNOWLEDGE_PROPERTIES_KEY, KNOWLEDGE_REVISION_KEY, KNOWLEDGE_SAVE_KEY, KNOWLEDGE_SOURCE_KEY,
    KNOWLEDGE_STATE_KEY, KnowledgeLoad, knowledge_document_bindings, property_pick, split_pick,
};
use systemprompt_ui_views::knowledge::modes::KnowledgeMode;

use crate::knowledge_document_support::{KnowledgeApp, has_prefix, view};
use crate::views_support::{
    REGULAR, WIDE, assert_state, assert_still, find, has, matrix, run, sizes,
};

fn app(load: KnowledgeLoad, mode: KnowledgeMode, size: SizeClass) -> KnowledgeApp {
    let mut a = KnowledgeApp::new(load, size);
    a.page.modes.mode = mode;
    a
}

#[test]
fn every_load_state_draws_at_every_size_brand_and_scheme() {
    let loads = [
        KnowledgeLoad::Nothing,
        KnowledgeLoad::Loading,
        KnowledgeLoad::Ready,
        KnowledgeLoad::Offline,
        KnowledgeLoad::Refused {
            reason: "Only the Finance group can open this space.".to_owned(),
        },
        KnowledgeLoad::Failed {
            cause: "The knowledge service did not answer.".to_owned(),
        },
    ];
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in &loads {
                let mut a = app(load.clone(), KnowledgeMode::Read, size);
                a.brand = brand;
                a.dark = dark;
                let rt = run(a, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, KNOWLEDGE_DOCUMENT_KEY).role, "region");
                let ready = matches!(load, KnowledgeLoad::Ready | KnowledgeLoad::Offline);
                assert_eq!(has(&rt, KNOWLEDGE_BODY_KEY), ready);
                assert_eq!(has(&rt, KNOWLEDGE_STATE_KEY), !ready);
            }
        }
    }
}

#[test]
fn every_mode_draws_at_every_size() {
    for (size, window) in sizes() {
        for mode in [
            KnowledgeMode::Read,
            KnowledgeMode::Edit,
            KnowledgeMode::Source,
        ] {
            let rt = run(app(KnowledgeLoad::Ready, mode, size), view, window, false);
            assert_still(&rt);
            assert_state(&rt, size);
            assert_eq!(has(&rt, KNOWLEDGE_BODY_KEY), mode == KnowledgeMode::Read);
            assert_eq!(
                has(&rt, KNOWLEDGE_SOURCE_KEY),
                mode == KnowledgeMode::Source
            );
            assert_eq!(has(&rt, KNOWLEDGE_EDITOR_KEY), mode == KnowledgeMode::Edit);
            assert_eq!(has(&rt, KNOWLEDGE_SAVE_KEY), mode == KnowledgeMode::Edit);
            assert!(has(&rt, KNOWLEDGE_FILES_KEY));
        }
    }
}

#[test]
fn the_revision_and_properties_read_in_words() {
    let rt = run(
        app(KnowledgeLoad::Ready, KnowledgeMode::Read, SizeClass::Wide),
        view,
        WIDE,
        false,
    );
    let label = |key: &str| find(&rt, key).label.unwrap_or_default();
    assert_eq!(
        label(KNOWLEDGE_REVISION_KEY),
        "Revision 4, edited by Ana 2 hours ago"
    );
    assert_eq!(label("knowledge-prop-canon"), "Canonical state: Verified");
    assert_eq!(label("knowledge-prop-reviewed"), "Reviewed: Yes");
    assert_eq!(label("knowledge-prop-topics"), "Topics: Operations");
    assert_eq!(label("knowledge-prop-review"), "Review on: Not set");
    assert!(has(&rt, KNOWLEDGE_PROPERTIES_KEY));
    assert!(has(&rt, "knowledge-file-f2"));
}

#[test]
fn compact_folds_the_properties_away() {
    let mut a = app(
        KnowledgeLoad::Ready,
        KnowledgeMode::Read,
        SizeClass::Compact,
    );
    a.page.properties_open = false;
    let rt = run(a, view, crate::views_support::COMPACT, false);
    assert!(!has(&rt, KNOWLEDGE_PROPERTIES_KEY));
    assert!(has(&rt, "knowledge-properties-toggle"));
}

#[test]
fn edit_mode_draws_each_property_editor() {
    let rt = run(
        app(
            KnowledgeLoad::Ready,
            KnowledgeMode::Edit,
            SizeClass::Regular,
        ),
        view,
        REGULAR,
        false,
    );
    for key in ["canon", "owner", "reviewed", "topics", "review"] {
        assert!(has_prefix(&rt, &format!("knowledge-prop-{key}")), "{key}");
    }
    assert!(has(&rt, "knowledge-tag-topics-ops"));
    assert!(has(&rt, "knowledge-title-field"));
}

#[test]
fn the_save_bar_says_where_the_edit_stands() {
    let cases = [
        (DocumentSave::Clean, "No changes"),
        (DocumentSave::Dirty, "Unsaved changes"),
        (DocumentSave::Saving, "Saving"),
        (DocumentSave::Saved, "Saved"),
    ];
    for (save, words) in cases {
        let mut a = app(
            KnowledgeLoad::Ready,
            KnowledgeMode::Edit,
            SizeClass::Regular,
        );
        a.page.save = save;
        let rt = run(a, view, REGULAR, false);
        assert_eq!(
            find(&rt, "knowledge-save-status").label.unwrap_or_default(),
            words
        );
        assert!(!has(&rt, KNOWLEDGE_CONFLICT_KEY));
    }
}

#[test]
fn a_newer_revision_offers_both_choices() {
    for (size, window) in sizes() {
        let mut a = app(KnowledgeLoad::Ready, KnowledgeMode::Edit, size);
        a.page.save = DocumentSave::Conflict {
            theirs: DocumentRevision {
                number: 5,
                by: Some("Bram".to_owned()),
                ago: Elapsed::Minutes(3),
            },
        };
        let rt = run(a, view, window, false);
        assert_state(&rt, size);
        assert!(has(&rt, KNOWLEDGE_CONFLICT_KEY));
        assert!(has(&rt, "knowledge-keep-mine"));
        assert!(has(&rt, "knowledge-take-theirs"));
    }
    for save in [
        DocumentSave::Failed {
            cause: "Timed out.".to_owned(),
        },
        DocumentSave::Offline,
    ] {
        let mut a = app(
            KnowledgeLoad::Ready,
            KnowledgeMode::Edit,
            SizeClass::Regular,
        );
        a.page.save = save;
        let rt = run(a, view, REGULAR, false);
        assert!(has(&rt, KNOWLEDGE_CONFLICT_KEY));
    }
}

#[test]
fn discarding_asks_first_in_the_readers_language() {
    let mut a = app(
        KnowledgeLoad::Ready,
        KnowledgeMode::Edit,
        SizeClass::Regular,
    );
    a.page.confirm_discard = true;
    a.page.locale = Locale::Nl;
    let rt = run(a, view, REGULAR, false);
    assert!(has(&rt, &format!("{KNOWLEDGE_DISCARD_KEY}-dialog")));
    assert!(has(&rt, "knowledge-discard-confirm"));
}

#[test]
fn picks_travel_as_one_row_and_every_language_has_a_table() {
    let pick = property_pick("canon", "draft");
    assert_eq!(split_pick(&pick), Some(("canon", "draft")));
    for l in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(knowledge_document_bindings(l).len(), 19);
    }
}

// Why: with no document open the pane says so with a glyph, a title and
// the way to open one, not a lone line.
#[test]
fn no_document_open_is_a_designed_empty_state() {
    let rt = run(
        app(
            KnowledgeLoad::Nothing,
            KnowledgeMode::Read,
            SizeClass::Regular,
        ),
        view,
        REGULAR,
        false,
    );
    assert_eq!(
        find(&rt, KNOWLEDGE_STATE_KEY).label.as_deref(),
        Some("No document open")
    );
    assert!(has(&rt, &format!("{KNOWLEDGE_STATE_KEY}-line")));
}
