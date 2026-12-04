use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::page::Place;
use systemprompt_ui_views::components::theme::rune::{
    Cx, El, ElementInfo, Key, Runtime, TextEdit, col,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::tree::{
    DocTree, DocTreeHost, DocTreeInput, DocTreeIntent, knowledge_tree, row_key,
};
use systemprompt_ui_views::knowledge::{
    KNOWLEDGE_PAGE_KEY, KnowledgeColumns, KnowledgeRead, knowledge_page,
};

use crate::knowledge_tree_states::{id, tree};
use crate::views_support::{BRAND, REGULAR, find, focused, has, press, read, run, tokens};

const SMALL: (f32, f32) = (1000.0, 700.0);

struct App {
    tree: DocTree,
    rename: TextEdit,
    drag: DragState,
    intents: Vec<DocTreeIntent>,
    created: usize,
}

fn send(app: &mut App, intent: DocTreeIntent) {
    app.intents.push(intent);
}

fn moved(_: &mut App, _: usize, _: usize) {}

const HOST: DocTreeHost<App> = DocTreeHost {
    send,
    drag: |a| &mut a.drag,
    moved,
    rename: |a, _| &mut a.rename,
};

fn app(tree: DocTree) -> App {
    App {
        tree,
        rename: TextEdit::default(),
        drag: DragState::default(),
        intents: Vec::new(),
        created: 0,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let input = DocTreeInput {
        rename: &app.rename,
        drag: &app.drag,
        reduced_motion: true,
    };
    let mut layer = Vec::new();
    let size = SizeClass::Regular;
    let side = knowledge_tree(t, (&app.tree, &input), HOST, size, &mut layer);
    let action = ButtonProps::new("knowledge-new", "New document")
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Small)
        .view(t, |a: &mut App| a.created += 1);
    let columns = KnowledgeColumns {
        side,
        document: col().key("document").w_full().h_full(),
        access: None,
        actions: vec![action],
    };
    let place = (Place::Centre, SizeClass::Regular);
    col()
        .key("host")
        .w_full()
        .h_full()
        .child(knowledge_page(t, columns, place, Locale::En))
        .children(layer)
}

fn inside(outer: [f32; 4], inner: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.5 && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
}

fn within_card(all: &[ElementInfo], index: usize) -> Option<usize> {
    let mut at = all[index].parent;
    while let Some(p) = at {
        if all[p].key.as_deref().is_some_and(|k| k.ends_with("-card")) {
            return Some(p);
        }
        at = all[p].parent;
    }
    None
}

fn assert_fits(rt: &Runtime<App>) {
    let all = rt.elements();
    for (i, e) in all.iter().enumerate().filter(|(_, e)| !e.exiting) {
        assert!(
            e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= SMALL.0 + 0.5,
            "{:?} {:?}",
            e.key,
            e.rect
        );
        if let Some(card) = within_card(&all, i) {
            assert!(
                inside(all[card].rect, e.rect),
                "{:?} leaves its card",
                e.key
            );
        }
    }
}

#[test]
fn knowledge_page_has_its_title_and_main_regions() {
    let rt = run(app(tree()), view, REGULAR, false);
    assert!(has(&rt, KNOWLEDGE_PAGE_KEY));
    let title = find(&rt, "knowledge-page-title");
    assert_eq!(title.role, "heading");
    assert!(has(&rt, "knowledge-page-description"));
    for key in ["knowledge-side-column", "knowledge-document-column"] {
        assert_eq!(find(&rt, key).role, "region", "{key}");
    }
}

#[test]
fn knowledge_primary_action_is_reached_and_pressed_by_keyboard() {
    {
        let key = Key::Text(" ".into());
        let mut rt = run(app(tree()), view, REGULAR, false);
        for _ in 0..40 {
            if focused(&rt).as_deref() == Some("knowledge-new") {
                break;
            }
            press(&mut rt, Key::Tab);
        }
        assert_eq!(focused(&rt).as_deref(), Some("knowledge-new"));
        press(&mut rt, key);
        rt.frame(0.0);
        assert_eq!(read(&mut rt, |a| a.created), 1);
    }
}

#[test]
fn knowledge_nothing_is_wider_than_its_card_or_a_small_window() {
    let failed = DocTree::new(KnowledgeRead::Failed {
        cause: "The instance did not answer".to_owned(),
    });
    for state in [tree(), DocTree::new(KnowledgeRead::Ready), failed] {
        let rt = run(app(state), view, SMALL, false);
        assert_fits(&rt);
    }
}

#[test]
fn knowledge_focused_tree_row_reads_selected() {
    let mut t = tree();
    t.focus = Some(id("backups"));
    let rt = run(app(t), view, SMALL, false);
    let row = find(&rt, &row_key("backups"));
    assert_eq!(row.role, "treeitem");
    assert!(row.item_selected);
    assert!(!find(&rt, &row_key("mig-17")).item_selected);
}

#[test]
fn knowledge_tab_focus_lands_on_the_expected_key() {
    let mut rt = run(app(tree()), view, SMALL, false);
    let mut seen = Vec::new();
    for _ in 0..40 {
        press(&mut rt, Key::Tab);
        if let Some(key) = focused(&rt) {
            seen.push(key);
        }
    }
    assert!(seen.iter().any(|k| k == "knowledge-new"), "{seen:?}");
    assert!(seen.iter().any(|k| *k == row_key("mig-18")), "{seen:?}");
}

#[test]
fn knowledge_empty_and_failed_trees_render_their_designed_states() {
    let mut empty = DocTree::new(KnowledgeRead::Ready);
    empty.user = None;
    let rt = run(app(empty), view, REGULAR, false);
    assert_eq!(find(&rt, "doc-tree-empty").role, "status");
    assert!(has(&rt, "doc-tree-empty-title") && has(&rt, "doc-tree-empty-line"));
    assert!(has(&rt, "knowledge-page-title"));
    let failed = DocTree::new(KnowledgeRead::Failed {
        cause: "The instance did not answer".to_owned(),
    });
    let rt = run(app(failed), view, REGULAR, false);
    assert!(has(&rt, "doc-tree-load-failed"));
    assert!(!has(&rt, &row_key("mig-18")));
}
