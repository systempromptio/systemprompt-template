//! The knowledge base on the phone, in one column: the spaces and their
//! documents as a drill-down list under a search with its answer card, and a
//! pushed reader with the document's language switch. Editing is not
//! offered: the phone's client has no call to save a document.

mod act;
mod list;
mod reader;
mod search;
mod words;

pub(crate) use list::knowledge;
pub(crate) use reader::reader;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Arg, Catalogue};
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::typography::{TextRole, role};

use super::{Ctx, control, touch};
use crate::state::PhoneState;
use words::PhoneKnowledgeWords;

fn word(s: &PhoneState, key: PhoneKnowledgeWords) -> &'static str {
    key.text(s.locale)
}

fn say(s: &PhoneState, key: PhoneKnowledgeWords, args: &[Arg<'_>]) -> String {
    key.say(s.locale, args)
}

pub(crate) fn knowledge_title(s: &PhoneState) -> &'static str {
    word(s, PhoneKnowledgeWords::Title)
}

pub(crate) fn reader_title(s: &PhoneState) -> String {
    let page = &s.knowledge.page;
    if page.title.is_empty() {
        knowledge_title(s).to_owned()
    } else {
        page.title.clone()
    }
}

// Why: the knowledge base's way in, beside the Library's on the Documents page.
pub(crate) fn entry(c: &Ctx<'_>, s: &PhoneState) -> El {
    touch(
        ButtonProps::new("open-knowledge", knowledge_title(s))
            .size(control(c.size))
            .kind(ButtonKind::Secondary)
            .view(c.t, PhoneState::knowledge_enter),
        c,
    )
}

// Why: one muted line in a list's place, said as a status.
fn status(c: &Ctx<'_>, key: &str, words: String) -> El {
    role(c.t, c.size, TextRole::Body, words.clone())
        .key(key.to_owned())
        .role("status")
        .label(words)
        .color(c.t.phone.text_tertiary)
        .wrap()
        .w_full()
        .px(c.t.layout.space.md)
}
