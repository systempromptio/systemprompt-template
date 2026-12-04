//! The knowledge base on the grouped ground, drawn from its section: the
//! spaces as a drill-down list with the search and its answer above it, one
//! page pushed over the list as rendered Markdown in one of its languages,
//! and what stands over either (a new page's title, an edit on a bottom
//! sheet, the question before the bin).

mod list;
mod over;
mod reader;
mod search;
mod words;

pub(crate) use list::knowledge;
pub(crate) use reader::reader;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Arg, Catalogue};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::rune::{El, LiveRegion};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::{TextRole, role};
use systemprompt_ui_sections::knowledge::KnowledgeIntent;

use super::nav::glyph_box;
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
    s.knowledge
        .page()
        .map_or_else(|| knowledge_title(s).to_owned(), |page| page.title.clone())
}

// Why: the knowledge base's way in, on the Documents page.
pub(crate) fn entry(c: &Ctx<'_>, s: &PhoneState) -> El {
    let row = GroupedRow::new("open-knowledge", knowledge_title(s))
        .leading(glyph_box(c, &kit_glyphs::FILE_TEXT))
        .chevron()
        .on_press(PhoneState::knowledge_enter)
        .build(c.t);
    let inset = grouped::inset(c.t, Some(Avatar::default_side(c.t)));
    GroupedCard::new("open-knowledge-card", inset)
        .rows([row])
        .build(c.t)
}

fn send(intent: KnowledgeIntent) -> impl Fn(&mut PhoneState) + Clone + 'static {
    move |s: &mut PhoneState| s.knowledge_intent(intent.clone())
}

fn button(
    c: &Ctx<'_>,
    (key, words, kind): (&str, &str, ButtonKind),
    busy: bool,
    intent: KnowledgeIntent,
) -> El {
    touch(
        ButtonProps::new(key.to_owned(), words.to_owned())
            .size(control(c.size))
            .kind(kind)
            .busy(busy)
            .view(c.t, send(intent)),
        c,
    )
}

// Why: what was last done or refused, said once above the page.
fn notice(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let said = s.knowledge.notice?.text(s.locale);
    Some(
        InlineNotice::new("kb-notice", said)
            .size_class(c.size)
            .build(c.t)
            .live_region(LiveRegion::Polite),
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
