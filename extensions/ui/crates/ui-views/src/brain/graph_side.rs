//! The subject opened beside the graph: the facts about it, each opening the
//! fact.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::cards::small;
use super::model::{BrainPage, SubjectOpen};
use super::page::read_state;
use super::strings::MoreWords as M;
use super::{BrainIntent, Dispatch, strings};
use crate::governance::muted_line;

pub(super) const INSPECTOR_KEY: &str = "subject-inspector";
const LOADING_ROWS: usize = 3;
const TITLE_LINES: usize = 2;

pub(super) fn inspector<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    open: &SubjectOpen,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let mut body = col().key("subject-body").w_full().gap(t.layout.space.xs);
    if let Some(state) = read_state(
        t,
        "subject-facts",
        &open.facts,
        (size, locale),
        (LOADING_ROWS, send),
    ) {
        body = body.child(state);
    } else if let Load::Ready(facts) = &open.facts {
        body = body.child(
            SectionHeader::new("subject-head", M::SubjectFacts.text(locale))
                .count(facts.len())
                .build(t),
        );
        if facts.is_empty() {
            body = body.child(muted_line(
                t,
                "subject-none",
                M::SubjectNone.text(locale),
                size,
            ));
        }
        body = body.children(facts.iter().map(|fact| {
            let id = fact.id.clone();
            ListRow::new(
                format!("subject-fact-{}", fact.id.as_str()),
                fact.statement.clone(),
            )
            .subtitle(format!(
                "{}, {}",
                page.kind_name(&fact.kind),
                strings::status(locale, fact.status)
            ))
            .tall()
            .title_lines(TITLE_LINES)
            .size_class(size)
            .on_press(move |state: &mut S| send(state, BrainIntent::OpenFact(id.clone())))
            .build(t)
        }));
    }
    Card::new(INSPECTOR_KEY)
        .title(open.label.clone(), None)
        .child(body)
        .action(small(
            t,
            (
                "subject-close",
                M::BackToGraph.text(locale),
                ButtonKind::Ghost,
            ),
            (false, false),
            size,
            (send, BrainIntent::CloseSubject),
        ))
        .build(t)
}
