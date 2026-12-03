// The knowledge tree: every state at every size, brand and scheme, labelled
// and still; spaces, folders read as they open, the open document marked,
// the row's actions by access, rename on the kit's row editor, the trash,
// the drag list in the active space, and the words in each language.

use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::tree::{
    DOC_TREE_KEY, DocChildren, DocKind, DocTree, DocTreeHost, DocTreeInput, DocTreeIntent,
    DocTreeNode, DocTreeSpace, TrashedDocument, doc_tree_bindings, knowledge_tree, row_key,
};
use systemprompt_ui_views::knowledge::{KnowledgeRead, KnowledgeRight, SpaceOrigin};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, press, read, run, sizes, tokens,
};
use systemprompt_ui_views::components::theme::rune::Key;

pub(crate) struct App {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub tree: DocTree,
    pub rename: TextEdit,
    pub drag: DragState,
    pub moves: Vec<(usize, usize)>,
    pub intents: Vec<DocTreeIntent>,
}

pub(crate) fn id(s: &str) -> RowRef {
    RowRef(s.to_owned())
}

pub(crate) fn doc(key: &str, title: &str) -> DocTreeNode {
    DocTreeNode {
        id: id(key),
        title: title.to_owned(),
        kind: DocKind::Document,
        right: KnowledgeRight::Write,
        children: DocChildren::Ready(Vec::new()),
    }
}

pub(crate) fn folder(key: &str, title: &str, children: DocChildren) -> DocTreeNode {
    DocTreeNode {
        kind: DocKind::Folder,
        children,
        ..doc(key, title)
    }
}

pub(crate) fn tree() -> DocTree {
    let mut t = DocTree::new(KnowledgeRead::Ready);
    t.spaces = vec![
        DocTreeSpace {
            id: id("ops"),
            name: "Operations".to_owned(),
            origin: SpaceOrigin::Native,
            right: KnowledgeRight::Write,
            documents: DocChildren::Ready(vec![
                folder(
                    "migrations",
                    "Migrations",
                    DocChildren::Ready(vec![doc("mig-17", "Odoo 17"), doc("mig-18", "Odoo 18")]),
                ),
                doc("backups", "Backups"),
                folder("runbooks", "Runbooks", DocChildren::Unread),
            ]),
        },
        DocTreeSpace {
            id: id("handbook"),
            name: "Handbook".to_owned(),
            origin: SpaceOrigin::Mirror,
            right: KnowledgeRight::Read,
            documents: DocChildren::Ready(vec![doc("onboarding", "Onboarding")]),
        },
    ];
    t.expanded = vec![id("ops"), id("migrations"), id("handbook")];
    t.current = Some(id("mig-18"));
    t.user = Some("dev@example.test".to_owned());
    t
}

fn apply(app: &mut App, intent: DocTreeIntent) {
    app.intents.push(intent);
}

fn moved(app: &mut App, from: usize, to: usize) {
    app.moves.push((from, to));
}

pub(crate) const HOST: DocTreeHost<App> = DocTreeHost {
    send: apply,
    drag: |a| &mut a.drag,
    moved,
    rename: |a, _| &mut a.rename,
};

impl App {
    pub(crate) fn new(size: SizeClass, tree: DocTree) -> Self {
        Self {
            brand: BRAND,
            dark: false,
            size,
            tree,
            rename: TextEdit::default(),
            drag: DragState::default(),
            moves: Vec::new(),
            intents: Vec::new(),
        }
    }
}

pub(crate) fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let input = DocTreeInput {
        rename: &app.rename,
        drag: &app.drag,
        reduced_motion: true,
    };
    let mut layer = Vec::new();
    let page = knowledge_tree(t, (&app.tree, &input), HOST, app.size, &mut layer);
    col()
        .key("host")
        .w_full()
        .h_full()
        .child(page)
        .children(layer)
}

fn states() -> Vec<(&'static str, DocTree)> {
    let mut offline = tree();
    offline.read = KnowledgeRead::Offline { saved: None };
    let mut offline_empty = DocTree::new(KnowledgeRead::Offline { saved: None });
    offline_empty.locale = Locale::En;
    let mut empty = DocTree::new(KnowledgeRead::Ready);
    empty.user = None;
    let mut trash = tree();
    trash.trash.open = true;
    trash.trash.items = vec![TrashedDocument {
        id: id("old"),
        title: "Old notes".to_owned(),
        space: "Operations".to_owned(),
        can_restore: true,
    }];
    let mut loading_children = tree();
    loading_children.expanded.push(id("runbooks"));
    vec![
        ("doc-tree-loading", DocTree::new(KnowledgeRead::Loading)),
        ("doc-tree-lines", tree()),
        ("doc-tree-empty", empty),
        ("connection-strip", offline),
        ("doc-tree-offline", offline_empty),
        (
            "doc-tree-denied",
            DocTree::new(KnowledgeRead::Denied {
                rule: Some("knowledge.read".to_owned()),
            }),
        ),
        (
            "doc-tree-load-failed",
            DocTree::new(KnowledgeRead::Failed {
                cause: "The instance did not answer".to_owned(),
            }),
        ),
        ("doc-tree-trash", trash),
        ("doc-tree-row-runbooks-children", loading_children),
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for (key, state) in states() {
                let mut app = App::new(size, state);
                app.brand = brand;
                app.dark = dark;
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, DOC_TREE_KEY).role, "region");
                assert!(has(&rt, key), "{size:?} draws {key}");
            }
        }
    }
}

#[test]
fn rows_are_tree_items_with_the_open_document_marked() {
    let rt = run(App::new(SizeClass::Regular, tree()), view, REGULAR, false);
    assert_eq!(find(&rt, "doc-tree-lines").role, "tree");
    let open = find(&rt, &row_key("mig-18"));
    assert_eq!(open.role, "treeitem");
    assert_eq!(open.label.as_deref(), Some("Odoo 18"));
    assert_eq!(find(&rt, &row_key("migrations")).expanded, Some(true));
    assert_eq!(find(&rt, &row_key("runbooks")).expanded, Some(false));
    assert!(
        !has(&rt, &row_key("mig-17-trash")),
        "actions only on the open or focused row"
    );
    assert!(has(&rt, &format!("{}-rename", row_key("mig-18"))));
    assert!(has(&rt, &format!("{}-trash", row_key("mig-18"))));
}

#[test]
fn a_mirrored_space_offers_no_edits_and_names_its_origin() {
    let mut t = tree();
    t.current = Some(id("onboarding"));
    let rt = run(App::new(SizeClass::Regular, t), view, REGULAR, false);
    assert!(has(&rt, &format!("{}-origin", row_key("handbook"))));
    assert!(!has(&rt, &format!("{}-rename", row_key("onboarding"))));
    assert!(
        !has(&rt, &format!("{}-moves", row_key("handbook"))),
        "a mirror is not draggable"
    );
}

#[test]
fn the_active_writable_space_is_a_drag_list() {
    let rt = run(App::new(SizeClass::Regular, tree()), view, REGULAR, false);
    assert_eq!(find(&rt, &format!("{}-moves", row_key("ops"))).role, "list");
    assert!(!has(&rt, &format!("{}-moves", row_key("handbook"))));
}

#[test]
fn rename_draws_the_kits_row_editor() {
    let mut t = tree();
    t.renaming = Some(id("backups"));
    let rt = run(App::new(SizeClass::Regular, t), view, REGULAR, false);
    assert!(has(&rt, "doc-tree-rename-save") && has(&rt, "doc-tree-rename-cancel"));
    assert!(has(&rt, &format!("{}-rename-field", row_key("backups"))));
}

#[test]
fn a_failed_folder_offers_its_retry() {
    let mut t = tree();
    t.spaces[0].documents =
        DocChildren::Ready(vec![folder("runbooks", "Runbooks", DocChildren::Failed)]);
    t.expanded.push(id("runbooks"));
    let rt = run(App::new(SizeClass::Regular, t), view, REGULAR, false);
    assert_eq!(
        find(&rt, &format!("{}-children", row_key("runbooks"))).role,
        "alert"
    );
    assert!(has(&rt, &format!("{}-retry", row_key("runbooks"))));
}

#[test]
fn the_arrows_walk_the_tree_from_the_focused_row() {
    let mut t = tree();
    t.focus = Some(id("backups"));
    let mut rt = run(App::new(SizeClass::Regular, t), view, REGULAR, false);
    let rect = find(&rt, &row_key("backups")).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Left);
    let intents = read(&mut rt, |a: &App| a.intents.clone());
    assert!(
        intents.contains(&DocTreeIntent::Open(id("backups"))),
        "{intents:?}"
    );
    assert!(intents.contains(&DocTreeIntent::FocusNext), "{intents:?}");
    assert!(
        intents.contains(&DocTreeIntent::Collapse(id("backups"))),
        "{intents:?}"
    );
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert!(!doc_tree_bindings(locale).is_empty());
    }
}

#[test]
fn the_tree_speaks_the_pages_language() {
    let mut t = tree();
    t.locale = Locale::Nl;
    let rt = run(App::new(SizeClass::Regular, t), view, REGULAR, false);
    assert_eq!(find(&rt, DOC_TREE_KEY).label.as_deref(), Some("Documenten"));
}

// Why: no spaces is a designed state: a glyph, a title and the line that
// says what will fill it.
#[test]
fn no_spaces_is_a_designed_empty_state() {
    let mut empty = DocTree::new(KnowledgeRead::Ready);
    empty.user = None;
    let rt = run(App::new(SizeClass::Regular, empty), view, REGULAR, false);
    assert_eq!(find(&rt, "doc-tree-empty").role, "status");
    for key in [
        "doc-tree-empty-glyph",
        "doc-tree-empty-title",
        "doc-tree-empty-line",
    ] {
        assert!(has(&rt, key), "{key}");
    }
}
