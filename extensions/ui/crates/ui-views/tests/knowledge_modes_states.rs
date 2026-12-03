// The mode switch: each mode at each size, Edit disabled with its reason
// by access, in every language, and its intent table.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::document::KnowledgeLoad;
use systemprompt_ui_views::knowledge::modes::{
    EditBlocked, KNOWLEDGE_MODES_KEY, KNOWLEDGE_MODES_REASON_KEY, KnowledgeMode, KnowledgeModes,
    knowledge_modes_bindings,
};

use crate::knowledge_document_support::{KnowledgeApp, view};
use crate::views_support::{REGULAR, assert_state, find, has, run, sizes};

#[test]
fn the_switch_draws_at_every_size() {
    for (size, window) in sizes() {
        let rt = run(
            KnowledgeApp::new(KnowledgeLoad::Ready, size),
            view,
            window,
            false,
        );
        assert_state(&rt, size);
        assert!(has(&rt, KNOWLEDGE_MODES_KEY));
        assert!(!has(&rt, KNOWLEDGE_MODES_REASON_KEY));
    }
}

#[test]
fn edit_is_disabled_with_the_reason_the_source_gives() {
    let cases = [
        (
            EditBlocked::NoRights,
            Locale::En,
            "You can read this document, not edit it",
        ),
        (
            EditBlocked::Mirrored,
            Locale::Es,
            "Edítalo en su origen en Git",
        ),
        (
            EditBlocked::Trashed,
            Locale::Fr,
            "Ce document est dans la corbeille : restaurez-le pour le modifier",
        ),
        (
            EditBlocked::Offline,
            Locale::Nl,
            "Bewerken vraagt een verbinding",
        ),
    ];
    for (blocked, locale, words) in cases {
        let mut a = KnowledgeApp::new(KnowledgeLoad::Ready, SizeClass::Regular);
        a.page.modes.blocked = Some(blocked);
        a.page.modes.locale = locale;
        let rt = run(a, view, REGULAR, false);
        assert_eq!(
            find(&rt, KNOWLEDGE_MODES_REASON_KEY)
                .label
                .unwrap_or_default(),
            words
        );
    }
}

#[test]
fn the_model_and_the_table() {
    let modes = KnowledgeModes {
        locale: Locale::En,
        mode: KnowledgeMode::Source,
        blocked: None,
    };
    assert!(modes.can_edit());
    assert_eq!(modes.reason(), None);
    assert_eq!(knowledge_modes_bindings(Locale::Es).len(), 6);
}
