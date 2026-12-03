//! The answer card: the answer while it is written, its text and the
//! numbered sources that open their documents, the refusal when no
//! document answers, and the failure with its retry.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::typography;

use super::model::{DocAnswer, DocCitation};
use super::{DocSearchIntent, SearchSend};
use crate::governance::touch_height;
use crate::knowledge::strings::{KnowledgeWords as W, two};

pub const ANSWER_KEY: &str = "doc-search-answer";

fn citation<S: 'static>(
    t: &Tokens,
    c: &DocCitation,
    (l, size): (Locale, SizeClass),
    send: SearchSend<S>,
) -> El {
    let number = c.number.to_string();
    let label = two(W::Citation, l, [("number", &number), ("title", &c.title)]);
    let id = c.document.clone();
    ButtonProps::new(format!("{ANSWER_KEY}-source-{}", c.number), label)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| {
            send(s, DocSearchIntent::Open(id.clone()));
        })
        .description(c.space.clone())
        .min_h(touch_height(t, size))
}

fn answered<S: 'static>(
    t: &Tokens,
    (text, citations): (&str, &[DocCitation]),
    cx: (Locale, SizeClass),
    send: SearchSend<S>,
) -> El {
    let (l, size) = cx;
    let mut body = col()
        .key(format!("{ANSWER_KEY}-body"))
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::body(t, size, text.to_owned())
                .key(format!("{ANSWER_KEY}-text"))
                .wrap()
                .w_full(),
        );
    if !citations.is_empty() {
        body = body.child(
            col()
                .key(format!("{ANSWER_KEY}-sources"))
                .role("list")
                .label(W::Sources.text(l))
                .w_full()
                .gap(t.layout.space.xxs)
                .child(typography::meta(t, size, W::Sources.text(l)).a11y_hidden())
                .children(citations.iter().map(|c| citation(t, c, cx, send))),
        );
    }
    body
}

pub(super) fn answer_card<S: 'static>(
    t: &Tokens,
    answer: &DocAnswer,
    cx: (Locale, SizeClass),
    send: SearchSend<S>,
) -> Option<El> {
    let (l, size) = cx;
    let inner = match answer {
        DocAnswer::None => return None,
        DocAnswer::Asking => typography::caption(t, size, W::Asking.text(l))
            .key(format!("{ANSWER_KEY}-asking"))
            .role("status")
            .live_region(LiveRegion::Polite)
            .busy(true),
        DocAnswer::Answered { text, citations } => answered(t, (text, citations), cx, send),
        DocAnswer::NotFound => Callout::new(
            format!("{ANSWER_KEY}-refusal"),
            CalloutTone::Info,
            W::NotFoundTitle.text(l),
            W::NotFound.text(l),
        )
        .size_class(size)
        .build(t),
        DocAnswer::Failed { cause } => Callout::new(
            format!("{ANSWER_KEY}-failed"),
            CalloutTone::Danger,
            W::AnswerFailed.text(l),
            cause.clone(),
        )
        .size_class(size)
        .action(W::Retry.text(l), move |s: &mut S| {
            send(s, DocSearchIntent::Ask);
        })
        .build(t),
    };
    Some(
        Card::new(ANSWER_KEY)
            .title(W::AnswerTitle.text(l), None)
            .child(inner)
            .build(t)
            .role("region")
            .label(W::AnswerTitle.text(l)),
    )
}
