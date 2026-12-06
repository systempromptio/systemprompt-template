// The knowledge cache: nodes rebuilt only when the listing changes, the
// chosen node dropped when its folder goes, bodies kept for known documents
// only, levels asked once, and the page it hands the view.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::drive::knowledge::{KnowledgeBody, KnowledgeRead, KnowledgeStore};
use systemprompt_ui_views::drive::share::ShareLevel;
use systemprompt_ui_views::transcript::RowRef;

use crate::knowledge_model::listing;

fn r(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn markdown(source: &str) -> KnowledgeBody {
    KnowledgeBody::Markdown {
        source: source.to_owned(),
        truncated: false,
    }
}

fn stored() -> KnowledgeStore {
    let mut store = KnowledgeStore::default();
    assert!(store.refresh(listing()));
    store
}

#[test]
fn the_same_listing_does_not_rebuild_and_a_changed_one_does() {
    let mut store = stored();
    assert!(!store.refresh(listing()));
    let mut changed = listing();
    changed.folders.retain(|f| f.id != "draft");
    assert!(store.refresh(changed));
    assert!(store.nodes().iter().all(|n| n.id.0 != "draft"));
}

#[test]
fn a_node_that_goes_is_no_longer_chosen() {
    let mut store = stored();
    assert!(store.select(&r("pricing")));
    assert!(!store.select(&r("nowhere")));
    let mut changed = listing();
    changed.folders.retain(|f| f.id != "pricing");
    store.refresh(changed);
    assert!(store.node().is_none());
}

#[test]
fn bodies_are_kept_only_for_known_documents_and_a_failure_is_read_again() {
    let mut store = stored();
    assert!(!store.settle(&r("stranger"), markdown("x")));
    assert!(!store.settle(&r("on-en"), KnowledgeBody::Loading));
    assert!(store.needs(&r("on-en")));
    assert!(store.settle(&r("on-en"), markdown("# Welcome")));
    assert!(!store.needs(&r("on-en")));
    store.settle(
        &r("on-es"),
        KnowledgeBody::Failed {
            cause: "down".to_owned(),
        },
    );
    assert!(store.needs(&r("on-es")));
    store.forget();
    assert!(store.body(&r("on-es")).is_none());
    assert!(store.body(&r("on-en")).is_some());
}

#[test]
fn a_level_is_asked_once_until_a_retry_forgets() {
    let mut store = stored();
    assert!(store.ask("root"));
    assert!(!store.ask("root"));
    store.forget();
    assert!(store.ask("root"));
}

#[test]
fn the_page_opens_the_language_asked_or_english_marked_not_translated() {
    let mut store = stored();
    store.select(&r("onboarding"));
    store.settle(&r("on-en"), markdown("# Welcome"));
    let page = store.page(KnowledgeRead::Ready, Locale::Nl, None);
    let open = page.open.unwrap_or_else(|| panic!("open"));
    assert_eq!(open.document, Some(r("on-en")));
    assert!(!open.translated);
    assert_eq!(open.shown, Locale::En);
    assert_eq!(open.body, markdown("# Welcome"));
    assert_eq!(open.access.mine, Some(ShareLevel::View));
    assert!(!open.access.can_change());
    let page = store.page(
        KnowledgeRead::Ready,
        Locale::Es,
        Some((r("on-es"), markdown("# Bienvenida"))),
    );
    let open = page.open.unwrap_or_else(|| panic!("open"));
    assert!(open.translated);
    assert_eq!(open.body, markdown("# Bienvenida"));
}

#[test]
fn an_empty_folder_opens_with_no_document_and_an_owner_may_change_access() {
    let mut store = stored();
    store.select(&r("draft"));
    let open = store
        .page(KnowledgeRead::Ready, Locale::En, None)
        .open
        .unwrap_or_else(|| panic!("open"));
    assert!(open.document.is_none());
    store.select(&r("pricing"));
    let open = store
        .page(KnowledgeRead::Ready, Locale::Fr, None)
        .open
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(open.body, KnowledgeBody::Loading);
    assert!(open.access.can_change());
}
