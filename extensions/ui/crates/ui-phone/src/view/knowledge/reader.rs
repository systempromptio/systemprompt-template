//! One page of the knowledge base: its languages, its Markdown rendered,
//! and, for an account that may write, the edit and the bin.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_sections::knowledge::{KnowledgeIntent, KnowledgeLoad, PageRead};
use systemprompt_ui_views::knowledge::language::language_name;

use super::super::Ctx;
use super::super::states::scroll_page;
use super::words::PhoneKnowledgeWords as W;
use super::{button, notice, over, reader_title, status, word};
use crate::state::PhoneState;

fn languages(c: &Ctx<'_>, s: &PhoneState, page: &PageRead) -> Option<El> {
    if page.langs.len() < 2 {
        return None;
    }
    let selected = page.langs.iter().position(|l| l == &page.lang);
    let names = page.langs.iter().map(|l| language_name(l)).collect();
    Some(
        SegmentedProps::new("kb-languages", word(s, W::Language), names)
            .selected(selected)
            .view(c.t, |s: &mut PhoneState, index| {
                s.knowledge_intent(KnowledgeIntent::Language(index));
            }),
    )
}

fn body(c: &Ctx<'_>, s: &PhoneState, page: &PageRead) -> El {
    if page.body.trim().is_empty() {
        return status(c, "kb-body-empty", word(s, W::BodyEmpty).to_owned());
    }
    let text = Markdown::new("kb-markdown", page.body.clone())
        .label(page.title.clone())
        .view(c.t, |_: &mut PhoneState, _| {});
    col()
        .key("kb-body")
        .w_full()
        .px(c.t.layout.space.md)
        .child(text)
}

// Why: an account that may only read sees no control it cannot use.
fn actions(c: &Ctx<'_>, s: &PhoneState, page: &PageRead) -> Option<El> {
    if !page.may_write {
        return None;
    }
    let edit = ("kb-edit", word(s, W::EditPage), ButtonKind::Secondary);
    let bin = ("kb-bin", word(s, W::Bin), ButtonKind::Danger);
    Some(
        row()
            .key("kb-actions")
            .role("group")
            .label(word(s, W::Actions))
            .w_full()
            .gap(c.t.layout.space.sm)
            .child(button(c, edit, false, KnowledgeIntent::EditPage).grow(1.0))
            .child(button(c, bin, false, KnowledgeIntent::AskBin).grow(1.0)),
    )
}

pub(crate) fn reader(c: &Ctx<'_>, s: &PhoneState) -> El {
    over::over(c, s, true);
    let mut children: Vec<El> = notice(c, s).into_iter().collect();
    let open = s.knowledge.opened.as_ref();
    let load = open.map_or(KnowledgeLoad::Loading, |open| open.load);
    if let KnowledgeLoad::Failed(problem) = load {
        let why = problem.text(s.locale);
        children.push(
            InlineNotice::new(
                "kb-open-failed",
                format!("{} {why}", word(s, W::OpenFailed)),
            )
            .size_class(c.size)
            .build(c.t),
        );
    }
    match open.and_then(|open| open.page.as_ref()) {
        Some(page) => {
            children.extend(languages(c, s, page));
            children.extend(actions(c, s, page));
            children.push(body(c, s, page));
        },
        None if matches!(load, KnowledgeLoad::Failed(_)) => {},
        None => {
            children.push(status(c, "kb-opening", word(s, W::Opening).to_owned()).busy(true));
        },
    }
    scroll_page(c, s, "knowledge-document", &reader_title(s), children)
}
