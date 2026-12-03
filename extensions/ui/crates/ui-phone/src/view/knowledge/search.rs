//! The knowledge search: one field that searches and asks, the answer card
//! with its numbered sources, and the hits.

use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{TextRole, role};

use super::super::Ctx;
use super::words::PhoneKnowledgeWords as W;
use super::{say, status, word};
use crate::state::PhoneState;
use crate::state::knowledge::{PhoneKnowledgeAnswer, PhoneKnowledgeHit, PhoneKnowledgeLoad};

fn hit_row(c: &Ctx<'_>, key: String, title: &str, hit: &PhoneKnowledgeHit) -> El {
    let id = hit.document.clone();
    GroupedRow::new(key, title.to_owned())
        .subtitle(hit.snippet.clone())
        .label(format!("{title}, {}", hit.snippet))
        .chevron()
        .on_press(move |s: &mut PhoneState| s.knowledge_open(id.clone()))
        .build(c.t)
}

fn answer(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let key = "kb-answer";
    let line = |words: &str| Some(status(c, key, words.to_owned()));
    match &s.knowledge.answer {
        PhoneKnowledgeAnswer::None => None,
        PhoneKnowledgeAnswer::Asking => line(word(s, W::Asking)).map(|e| e.busy(true)),
        PhoneKnowledgeAnswer::NotFound => line(word(s, W::NotFound)),
        PhoneKnowledgeAnswer::NotOffered => line(word(s, W::NotOffered)),
        PhoneKnowledgeAnswer::Failed(why) => Some(
            InlineNotice::new(key, format!("{} {why}", word(s, W::AnswerFailed)))
                .size_class(c.size)
                .build(c.t),
        ),
        PhoneKnowledgeAnswer::Answered { text, sources } => {
            let rows = sources.iter().map(|(number, hit)| {
                let title = say(
                    s,
                    W::Source,
                    &[("number", &number.to_string()), ("title", &hit.title)],
                );
                hit_row(c, format!("kb-source-{number}"), &title, hit)
            });
            let body = role(c.t, c.size, TextRole::Body, text.clone())
                .key("kb-answer-text")
                .color(c.t.phone.text)
                .wrap()
                .w_full()
                .px(c.t.layout.space.md);
            Some(
                col()
                    .key(key)
                    .role("group")
                    .label(word(s, W::Answer))
                    .w_full()
                    .gap(c.t.layout.space.sm)
                    .child(grouped::section_label(
                        c.t,
                        "kb-answer-heading",
                        word(s, W::Answer),
                    ))
                    .child(body)
                    .child(
                        GroupedCard::new("kb-sources", grouped::inset(c.t, None))
                            .rows(rows)
                            .build(c.t),
                    ),
            )
        },
    }
}

fn hits(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let kb = &s.knowledge;
    match &kb.searched {
        PhoneKnowledgeLoad::Idle => Vec::new(),
        PhoneKnowledgeLoad::Loading => {
            vec![status(c, "kb-hits", word(s, W::Searching).to_owned()).busy(true)]
        },
        PhoneKnowledgeLoad::NotOffered => {
            vec![status(c, "kb-hits", word(s, W::NotOffered).to_owned())]
        },
        PhoneKnowledgeLoad::Failed(why) => vec![
            InlineNotice::new("kb-hits", format!("{} {why}", word(s, W::SearchFailed)))
                .size_class(c.size)
                .build(c.t),
        ],
        PhoneKnowledgeLoad::Ready if kb.hits.is_empty() => {
            let query = kb.query.text.trim().to_owned();
            vec![status(
                c,
                "kb-hits",
                say(s, W::NoHits, &[("query", &query)]),
            )]
        },
        PhoneKnowledgeLoad::Ready => {
            let mut out = vec![grouped::section_label(
                c.t,
                "kb-hits-heading",
                word(s, W::Results),
            )];
            if kb.text_only {
                out.push(status(c, "kb-text-only", word(s, W::TextOnly).to_owned()));
            }
            let rows = kb
                .hits
                .iter()
                .enumerate()
                .map(|(i, hit)| hit_row(c, format!("kb-hit-{i}"), &hit.title, hit));
            out.push(
                GroupedCard::new("kb-hits", grouped::inset(c.t, None))
                    .rows(rows)
                    .build(c.t),
            );
            out
        },
    }
}

pub(super) fn search(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let field = TextFieldProps::new("kb-search", word(s, W::Search))
        .placeholder(word(s, W::Search))
        .view_with(
            c.t,
            &s.knowledge.query,
            |s: &mut PhoneState| &mut s.knowledge.query,
            |input| input.on_submit(|s: &mut PhoneState, _| s.knowledge_search()),
        );
    let mut out = vec![field];
    out.extend(answer(c, s));
    out.extend(hits(c, s));
    out
}
