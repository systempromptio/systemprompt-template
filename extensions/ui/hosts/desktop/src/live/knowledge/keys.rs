//! Brain's keys: each table the palette lists for its parts, acted on while
//! the page shows. A key that names a row acts on the row in focus.

use systemprompt_ui_views::components::theme::rune::{Chord, KeyEvent};
use systemprompt_ui_views::frame::page_key as table_key;
use systemprompt_ui_views::knowledge::access::knowledge_access_bindings;
use systemprompt_ui_views::knowledge::console::knowledge_console_bindings;
use systemprompt_ui_views::knowledge::document::knowledge_document_bindings;
use systemprompt_ui_views::knowledge::language::knowledge_language_bindings;
use systemprompt_ui_views::knowledge::modes::knowledge_modes_bindings;
use systemprompt_ui_views::knowledge::search::doc_search_bindings;
use systemprompt_ui_views::knowledge::tree::doc_tree_bindings;
use systemprompt_ui_views::transcript::{Binding, Reach, RowRef};

use super::super::LiveApp;
use super::access_intents::access_intent;
use super::console::console_intent;
use super::document_intents::{document_intent, language_intent, modes_intent};
use super::search::search_intent;
use super::tree_intents::tree_intent;

fn row_key<I: Clone>(
    app: &mut LiveApp,
    ev: &KeyEvent,
    (table, focused): (&[Binding<I>], Option<RowRef>),
    send: fn(&mut LiveApp, I),
) -> bool {
    let intent = table.iter().find_map(|binding| match binding.reach {
        Reach::Chord(spec) if Chord::parse(spec).is_ok_and(|c| c.matches(ev)) => {
            binding.intent(focused.clone())
        },
        Reach::Chord(_) | Reach::Palette(_) => None,
    });
    intent.is_some_and(|intent| {
        send(app, intent);
        true
    })
}

// Why: the open document's keys first while one is open, then the search's
// when it holds results, then the tree's on its focused row.
pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    let l = app.locale;
    let k = &app.knowledge;
    let tree_row = k.focus.clone();
    let hit_row = k
        .search
        .page
        .focus
        .and_then(|at| k.search.page.hits().get(at).map(|h| h.document.clone()));
    let access_row = k.access.explain.clone();
    let doc_open = k.doc.id.is_some();
    let console_open = k.console.open;
    let access_open = k.access.open;
    (console_open && table_key(app, ev, &knowledge_console_bindings(l), console_intent))
        || (access_open
            && row_key(
                app,
                ev,
                (&knowledge_access_bindings(l), access_row),
                access_intent,
            ))
        || (doc_open
            && (table_key(app, ev, &knowledge_document_bindings(l), document_intent)
                || table_key(app, ev, &knowledge_modes_bindings(l), modes_intent)
                || table_key(app, ev, &knowledge_language_bindings(l), language_intent)))
        || (hit_row.is_some()
            && row_key(app, ev, (&doc_search_bindings(l), hit_row), search_intent))
        || row_key(app, ev, (&doc_tree_bindings(l), tree_row), tree_intent)
}
