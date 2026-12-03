//! The knowledge console for a manager of the knowledge base: the index's
//! figures read from the admin route, every space of the tree, and a new
//! space made by name. The console is offered once the route has answered,
//! which it does only to a manager.

use systemprompt_models::knowledge::exchange::KnowledgeConsole;
use systemprompt_models::knowledge::{NewKnowledgeSpace, PropertySchema};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::knowledge::console::{
    ConsoleFigures, ConsoleSpace, KnowledgeConsoleIntent, KnowledgeConsolePage,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::KnowledgeState;
use super::effect::{KnowledgeCall, KnowledgeProblem};
use super::events::toast;
use super::guard::{Leave, clear_to_leave};
use super::tree_intents::{read_tree, send};
use super::words::KnowledgeHostWords as W;

// Why: the language a space made here starts with; more are added on it later.
const FIRST_LANG: &str = "en";

/// The console as this window holds it.
#[derive(Debug, Default)]
pub struct ConsoleDesk {
    pub open: bool,
    // Why: the console route answered, so this person manages the base.
    pub manages: bool,
    pub figures: Option<KnowledgeConsole>,
    pub name: TextEdit,
    pub problem: Option<KnowledgeProblem>,
    pub creating: bool,
}

pub(super) fn read_console(app: &mut LiveApp) {
    send(app, KnowledgeCall::Console);
}

pub(super) fn show(app: &mut LiveApp) {
    app.knowledge.console.open = true;
    read_console(app);
}

pub fn open_console(app: &mut LiveApp) {
    if app.knowledge.console.manages && clear_to_leave(app, Leave::Console) {
        show(app);
    }
}

#[must_use]
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

fn create(app: &mut LiveApp) {
    let name = app.knowledge.console.name.text.trim().to_owned();
    let made = slug(&name);
    if made.is_empty() || app.knowledge.console.creating {
        return;
    }
    app.knowledge.console.creating = true;
    let space = NewKnowledgeSpace {
        slug: made,
        name,
        default_lang: FIRST_LANG.to_owned(),
        langs: vec![FIRST_LANG.to_owned()],
        properties: PropertySchema::default(),
    };
    send(app, KnowledgeCall::CreateSpace(Box::new(space)));
}

pub fn console_intent(app: &mut LiveApp, intent: KnowledgeConsoleIntent) {
    match intent {
        KnowledgeConsoleIntent::Close => app.knowledge.console.open = false,
        KnowledgeConsoleIntent::Create => create(app),
        KnowledgeConsoleIntent::Refresh => {
            read_console(app);
            read_tree(app);
        },
    }
}

pub(super) const fn on_console(
    app: &mut LiveApp,
    result: Result<KnowledgeConsole, KnowledgeProblem>,
) {
    let console = &mut app.knowledge.console;
    match result {
        Ok(figures) => {
            console.manages = true;
            console.figures = Some(figures);
            console.problem = None;
        },
        Err(KnowledgeProblem::Denied) => {
            console.manages = false;
            console.open = false;
            console.figures = None;
        },
        Err(problem) => console.problem = Some(problem),
    }
}

pub(super) fn on_space_created(app: &mut LiveApp, result: Result<(), KnowledgeProblem>) {
    app.knowledge.console.creating = false;
    match result {
        Ok(()) => {
            app.knowledge.console.name = TextEdit::default();
            read_console(app);
            read_tree(app);
        },
        Err(problem) => toast(app, W::NotCreatedSpace, problem),
    }
}

#[must_use]
pub fn console_page(k: &KnowledgeState, locale: Locale) -> KnowledgeConsolePage {
    let spaces = k
        .wire
        .iter()
        .flat_map(|w| &w.spaces)
        .map(|s| ConsoleSpace {
            id: RowRef(s.space.id.as_str().to_owned()),
            name: s.space.name.clone(),
            slug: s.space.slug.clone(),
            documents: s.documents.len(),
        })
        .collect();
    KnowledgeConsolePage {
        locale,
        figures: k.console.figures.map(|f| ConsoleFigures {
            spaces: f.spaces,
            documents: f.documents,
            variants: f.variants,
            chunks: f.chunks,
            assets: f.assets,
            pending: f.pending_index,
            failed: f.failed_index,
        }),
        spaces,
        problem: k.console.problem.map(|p| p.words().text(locale).to_owned()),
        creating: k.console.creating,
    }
}
