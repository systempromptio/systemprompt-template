//! One knowledge document, pushed over the list: its language switch, the
//! read-only line, and its body as paragraphs.

use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{TextRole, role};
use systemprompt_ui_views::knowledge::language::language_name;

use super::super::Ctx;
use super::super::states::grouped_page;
use super::words::PhoneKnowledgeWords as W;
use super::{reader_title, status, word};
use crate::state::PhoneState;
use crate::state::knowledge::PhoneKnowledgeLoad;

fn languages(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let page = &s.knowledge.page;
    if page.langs.len() < 2 {
        return None;
    }
    let selected = page.langs.iter().position(|l| l == &page.lang);
    let names = page.langs.iter().map(|l| language_name(l)).collect();
    Some(
        SegmentedProps::new("kb-languages", word(s, W::Language), names)
            .selected(selected)
            .view(c.t, PhoneState::knowledge_language),
    )
}

fn body(c: &Ctx<'_>, s: &PhoneState) -> El {
    let page = &s.knowledge.page;
    if page.paragraphs.is_empty() {
        return status(c, "kb-body-empty", word(s, W::BodyEmpty).to_owned());
    }
    col()
        .key("kb-body")
        .role("group")
        .label(page.title.clone())
        .w_full()
        .px(c.t.layout.space.md)
        .gap(c.t.layout.space.sm)
        .children(
            page.paragraphs
                .iter()
                .enumerate()
                .map(|(index, paragraph)| {
                    role(c.t, c.size, TextRole::Body, paragraph.clone())
                        .key(format!("kb-para-{index}"))
                        .color(c.t.phone.text)
                        .wrap()
                }),
        )
}

pub(crate) fn reader(c: &Ctx<'_>, s: &PhoneState) -> El {
    let page = &s.knowledge.page;
    let mut children = Vec::new();
    match &page.load {
        PhoneKnowledgeLoad::Idle | PhoneKnowledgeLoad::Loading => {
            children.push(status(c, "kb-opening", word(s, W::Opening).to_owned()).busy(true));
        },
        PhoneKnowledgeLoad::NotOffered => {
            children.push(status(
                c,
                "kb-not-offered",
                word(s, W::NotOffered).to_owned(),
            ));
        },
        PhoneKnowledgeLoad::Failed(why) => children.push(
            InlineNotice::new(
                "kb-open-failed",
                format!("{} {why}", word(s, W::OpenFailed)),
            )
            .size_class(c.size)
            .build(c.t),
        ),
        PhoneKnowledgeLoad::Ready => {
            children.extend(languages(c, s));
            children.push(status(c, "kb-read-only", word(s, W::ReadOnly).to_owned()));
            children.push(body(c, s));
        },
    }
    grouped_page(c, s, "knowledge-document", &reader_title(s), children)
}
