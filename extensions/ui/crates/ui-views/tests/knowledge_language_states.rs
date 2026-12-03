// The language switch: the variants with the missing ones marked, the
// fallback notice with and without the offer to write the missing variant,
// and its intent table.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::document::KnowledgeLoad;
use systemprompt_ui_views::knowledge::language::{
    KNOWLEDGE_FALLBACK_KEY, KNOWLEDGE_LANGUAGE_KEY, knowledge_language_bindings, language_name,
};

use crate::knowledge_document_support::{KnowledgeApp, fallback, has_prefix, view};
use crate::views_support::{REGULAR, assert_state, has, run, sizes};

#[test]
fn the_switch_and_the_fallback_draw_at_every_size() {
    for (size, window) in sizes() {
        let mut a = KnowledgeApp::new(KnowledgeLoad::Ready, size);
        fallback(&mut a.page);
        let rt = run(a, view, window, false);
        assert_state(&rt, size);
        assert!(has_prefix(&rt, KNOWLEDGE_LANGUAGE_KEY));
        assert!(has(&rt, KNOWLEDGE_FALLBACK_KEY));
    }
}

#[test]
fn no_fallback_no_notice_and_the_states_of_the_offer() {
    let rt = run(
        KnowledgeApp::new(KnowledgeLoad::Ready, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    assert!(!has(&rt, KNOWLEDGE_FALLBACK_KEY));
    for (can, creating) in [(false, false), (true, true)] {
        let mut a = KnowledgeApp::new(KnowledgeLoad::Ready, SizeClass::Regular);
        fallback(&mut a.page);
        a.page.languages.can_create = can;
        a.page.languages.creating = creating;
        a.page.languages.locale = Locale::Fr;
        let rt = run(a, view, REGULAR, false);
        assert!(has(&rt, KNOWLEDGE_FALLBACK_KEY));
    }
}

#[test]
fn names_and_the_table() {
    assert_eq!(language_name("xx"), "XX");
    assert_ne!(language_name("es"), "ES");
    assert_eq!(knowledge_language_bindings(Locale::Nl).len(), 6);
}
