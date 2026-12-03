//! What blocks a session, at the foot of its turns: the pending question
//! with its options and reply field, and each permission with approve and
//! deny.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::grouped::{self, GroupedCard};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography::{TextRole, role};

use super::super::Ctx;
use super::frame::{button, say, word};
use super::model::{RemotePermission, RemoteQuestion, RemoteQuestionItem};
use super::words::PhoneRemoteWords as W;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteState};

fn card(c: &Ctx<'_>, key: &str) -> El {
    let sp = &c.t.layout.space;
    col()
        .key(format!("{key}-body"))
        .w_full()
        .px(sp.md)
        .py(sp.md)
        .gap(sp.sm)
        .live_region(LiveRegion::Polite)
}

// Why: the card's surface comes from the grouped card, its one row a column.
fn carded(c: &Ctx<'_>, key: String, body: El) -> El {
    GroupedCard::new(key, grouped::inset(c.t, None))
        .rows([body])
        .build(c.t)
}

fn item<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    index: usize,
    item: &RemoteQuestionItem,
) -> El {
    let sp = &c.t.layout.space;
    let mut el = col()
        .key(format!("question-item-{index}"))
        .w_full()
        .gap(sp.xs);
    if let Some(header) = &item.header {
        el = el.child(role(c.t, c.size, TextRole::Meta, header.clone()).key("question-header"));
    }
    el = el.child(
        role(c.t, c.size, TextRole::BodyStrong, item.question.clone())
            .key("question-text")
            .role("heading")
            .wrap()
            .w_full(),
    );
    el.children(item.options.iter().enumerate().map(|(o, option)| {
        let chosen = r.is_chosen(index, &option.label);
        let label = option.label.clone();
        let words = option.description.as_ref().map_or_else(
            || option.label.clone(),
            |d| format!("{}: {d}", option.label),
        );
        button::<S>(
            c,
            (format!("question-option-{index}-{o}"), &words),
            if chosen {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            },
            move |r| r.choose(index, label.clone()),
        )
        .checked(chosen)
    }))
}

pub(super) fn question<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    q: &RemoteQuestion,
) -> El {
    let dismiss = q.id.clone();
    let key = format!("question-{}", q.id);
    let body = card(c, &key)
        .label(word(r, W::Question))
        .child(role(c.t, c.size, TextRole::Meta, word(r, W::Question)).key("question-title"))
        .children(
            q.items
                .iter()
                .enumerate()
                .map(|(i, it)| item::<S>(c, r, i, it)),
        )
        .child(
            TextFieldProps::new("question-reply", word(r, W::ReplyLabel))
                .placeholder(word(r, W::ReplyPlaceholder))
                .view(c.t, &r.reply, |s: &mut S| &mut s.remote().reply),
        )
        .child(
            row()
                .key("question-actions")
                .w_full()
                .gap(c.t.layout.space.sm)
                .child(
                    button::<S>(
                        c,
                        ("question-dismiss".to_owned(), word(r, W::Dismiss)),
                        ButtonKind::Ghost,
                        move |r| r.dismiss(dismiss.clone()),
                    )
                    .grow(1.0),
                )
                .child(
                    button::<S>(
                        c,
                        ("question-answer".to_owned(), word(r, W::Answer)),
                        ButtonKind::Primary,
                        PhoneRemoteState::answer,
                    )
                    .grow(1.0),
                ),
        );
    carded(c, key, body)
}

pub(super) fn permission<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    p: &RemotePermission,
) -> El {
    let title = say(r, W::Permission, &[("action", &p.action)]);
    let (allow, deny) = (p.id.clone(), p.id.clone());
    let key = format!("permission-{}", p.id);
    let mut el = card(c, &key).label(title.clone()).child(
        role(c.t, c.size, TextRole::BodyStrong, title)
            .key("permission-title")
            .role("heading")
            .wrap()
            .w_full(),
    );
    if let Some(message) = &p.message {
        el = el.child(
            role(c.t, c.size, TextRole::Body, message.clone())
                .key("permission-message")
                .wrap()
                .w_full(),
        );
    }
    let body = el
        .children(p.resources.iter().enumerate().map(|(i, res)| {
            role(c.t, c.size, TextRole::Mono, res.clone())
                .key(format!("permission-resource-{i}"))
                .wrap()
                .w_full()
        }))
        .child(
            row()
                .key("permission-actions")
                .w_full()
                .gap(c.t.layout.space.sm)
                .child(
                    button::<S>(
                        c,
                        (format!("permission-deny-{}", p.id), word(r, W::Deny)),
                        ButtonKind::Secondary,
                        move |r| r.decide(deny.clone(), false),
                    )
                    .grow(1.0),
                )
                .child(
                    button::<S>(
                        c,
                        (format!("permission-approve-{}", p.id), word(r, W::Approve)),
                        ButtonKind::Primary,
                        move |r| r.decide(allow.clone(), true),
                    )
                    .grow(1.0),
                ),
        );
    carded(c, key, body)
}
