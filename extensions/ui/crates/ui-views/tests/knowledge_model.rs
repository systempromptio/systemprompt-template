// Knowledge read from a Drive listing: language suffixes, folders as nodes
// with their documents keyed by language, the tree's depth and order, the
// document picked for a language with English standing in, and the share
// levels a document's access names.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::drive::knowledge::{
    KnowledgeListing, ListedDocument, ListedFolder, access_level, can_change, language_of, nodes,
};
use systemprompt_ui_views::drive::share::ShareLevel;

pub(crate) fn folder(id: &str, parent: Option<&str>, name: &str) -> ListedFolder {
    ListedFolder {
        id: id.to_owned(),
        parent: parent.map(str::to_owned),
        name: name.to_owned(),
    }
}

pub(crate) fn doc(id: &str, folder: &str, name: &str, access: &str) -> ListedDocument {
    ListedDocument {
        id: id.to_owned(),
        folder: Some(folder.to_owned()),
        name: name.to_owned(),
        access: Some(access.to_owned()),
    }
}

pub(crate) fn listing() -> KnowledgeListing {
    KnowledgeListing {
        folders: vec![
            folder("root", None, "Knowledge"),
            folder("onboarding", Some("root"), "Onboarding"),
            folder("pricing", Some("root"), "Pricing"),
            folder("draft", Some("root"), "Drafts"),
            folder("plans", None, "Plans"),
            folder("misc", Some("plans"), "Misc"),
            folder("faq", Some("misc"), "FAQ"),
        ],
        documents: vec![
            doc("on-es", "onboarding", "Welcome.es.md", "view"),
            doc("on-en", "onboarding", "Welcome.en.md", "view"),
            doc("pr-fr", "pricing", "Tarifs.fr.md", "owner"),
            doc("pl-1", "plans", "Roadmap.md", "edit"),
            doc("faq-nl", "faq", "Vragen.nl", "editor"),
        ],
    }
}

#[test]
fn a_language_is_the_suffix_before_the_extension_or_the_last_one() {
    assert_eq!(language_of("guide.en.md"), Some(Locale::En));
    assert_eq!(language_of("Guide.ES.MD"), Some(Locale::Es));
    assert_eq!(language_of("guide.fr"), Some(Locale::Fr));
    assert_eq!(language_of("gids.nl.txt"), Some(Locale::Nl));
    assert_eq!(language_of("guide.md"), None);
    assert_eq!(language_of("guide.de.md"), None);
    assert_eq!(language_of(".en"), None);
    assert_eq!(language_of("en"), None);
}

#[test]
fn folders_with_a_language_document_or_under_knowledge_are_nodes_in_tree_order() {
    let tree = nodes(&listing());
    let seen: Vec<(&str, u32)> = tree.iter().map(|n| (n.id.0.as_str(), n.depth)).collect();
    assert_eq!(
        seen,
        vec![
            ("faq", 0),
            ("root", 0),
            ("draft", 1),
            ("onboarding", 1),
            ("pricing", 1),
        ],
        "plans and misc hold no language document and sit under no Knowledge folder"
    );
}

#[test]
fn a_node_keys_its_documents_by_language_in_the_app_order() {
    let tree = nodes(&listing());
    let onboarding = tree
        .iter()
        .find(|n| n.id.0 == "onboarding")
        .unwrap_or_else(|| panic!("onboarding is a node"));
    assert_eq!(onboarding.languages(), vec![Locale::En, Locale::Es]);
    let draft = tree
        .iter()
        .find(|n| n.id.0 == "draft")
        .unwrap_or_else(|| panic!("an empty folder under Knowledge is a node"));
    assert_eq!(draft.documents.len(), 0);
}

#[test]
fn one_document_per_language_is_kept() {
    let mut list = listing();
    list.documents
        .push(doc("on-en-2", "onboarding", "Another.en.md", "view"));
    let tree = nodes(&list);
    let onboarding = tree
        .iter()
        .find(|n| n.id.0 == "onboarding")
        .unwrap_or_else(|| panic!("a node"));
    assert_eq!(onboarding.documents.len(), 2);
    assert_eq!(onboarding.documents[0].name, "Another.en.md");
}

#[test]
fn the_document_for_a_language_falls_back_to_english_then_to_the_first() {
    let tree = nodes(&listing());
    let find = |id: &str| {
        tree.iter()
            .find(|n| n.id.0 == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let es = find("onboarding")
        .pick(Locale::Es)
        .unwrap_or_else(|| panic!("es"));
    assert!(es.translated);
    assert_eq!(es.document.id.0, "on-es");
    let nl = find("onboarding")
        .pick(Locale::Nl)
        .unwrap_or_else(|| panic!("nl"));
    assert!(!nl.translated);
    assert_eq!(nl.document.locale, Locale::En);
    let fr = find("pricing")
        .pick(Locale::En)
        .unwrap_or_else(|| panic!("fr"));
    assert!(!fr.translated);
    assert_eq!(fr.document.locale, Locale::Fr);
    assert!(find("draft").pick(Locale::En).is_none());
}

#[test]
fn a_document_whose_folder_is_unlisted_and_a_loop_of_parents_are_safe() {
    let list = KnowledgeListing {
        folders: vec![folder("a", Some("b"), "A"), folder("b", Some("a"), "B")],
        documents: vec![
            doc("x", "gone", "X.en.md", "view"),
            doc("y", "a", "Y.en.md", "view"),
        ],
    };
    let tree = nodes(&list);
    assert!(tree.iter().all(|n| n.id.0 != "gone"));
    assert!(tree.len() <= 2);
}

#[test]
fn access_words_read_as_share_levels_and_only_share_or_owner_may_change() {
    assert_eq!(access_level("viewer"), Some(ShareLevel::View));
    assert_eq!(access_level("Comment"), Some(ShareLevel::Comment));
    assert_eq!(access_level("editor"), Some(ShareLevel::Edit));
    assert_eq!(access_level("share"), Some(ShareLevel::Share));
    assert_eq!(access_level("owner"), Some(ShareLevel::Owner));
    assert_eq!(access_level("nobody"), None);
    assert!(!can_change(Some(ShareLevel::Edit)));
    assert!(can_change(Some(ShareLevel::Share)));
    assert!(can_change(Some(ShareLevel::Owner)));
    assert!(!can_change(None));
}
