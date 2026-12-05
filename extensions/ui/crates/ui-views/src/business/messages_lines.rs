//! The thread's lines: each message with its author, text, files, card and
//! references, grouped under the day it was sent, and the button that reads
//! earlier ones.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::reference::reference_row;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, pressable};
use super::messages_rail::agent_badge;
use super::strings::{BizWords as W, say, word};
use super::{AuthorKind, CardKind, MessageLine, MessagesIntent, SystemCode, ThreadView};
use crate::governance::muted_line;

const fn card_word(kind: CardKind) -> W {
    match kind {
        CardKind::Session => W::CardSession,
        CardKind::Document => W::CardDocument,
        CardKind::Approval => W::CardApproval,
    }
}

const fn system_word(code: SystemCode) -> W {
    match code {
        SystemCode::AgentUnavailable => W::SystemAgentUnavailable,
        SystemCode::TurnBudgetSpent => W::SystemTurnBudgetSpent,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn line<S: 'static>(
    t: &Tokens,
    (m, l): (&MessageLine, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let key = format!("message-{}", m.id.0);
    let s = &t.layout.space;
    if let Some(code) = m.system.filter(|_| m.author_kind == AuthorKind::System) {
        return muted_line(t, &key, word(l, system_word(code)), size);
    }
    let author = if m.mine {
        word(l, W::You).to_owned()
    } else {
        m.author.clone()
    };
    let mut meta = format!("{author}, {}", m.when);
    if m.edited {
        meta = format!("{meta}, {}", word(l, W::Edited));
    }
    let body = if m.deleted {
        muted_line(
            t,
            &format!("{key}-deleted"),
            word(l, W::MessageDeleted),
            size,
        )
    } else {
        typography::body(t, size, m.body.clone()).wrap()
    };
    let files = m.attachments.iter().enumerate().map(|(i, name)| {
        Chip::new(
            format!("{key}-file-{i}"),
            say(l, W::Attachment, &[("name", name.as_str())]),
        )
        .build(t)
    });
    let card = m.card.as_ref().map(|card| {
        let entry = ListRow::new(format!("{key}-card"), card.title.clone())
            .meta(word(l, card_word(card.kind)));
        if card.openable {
            pressable(entry, size, send, MessagesIntent::OpenCard(card.id.clone())).build(t)
        } else {
            entry
                .subtitle(word(l, W::CardNotHere))
                .disabled(true)
                .size_class(size)
                .build(t)
        }
    });
    let refs = if m.deleted {
        None
    } else {
        reference_row(
            t,
            (&key, &m.body),
            size,
            (send, MessagesIntent::OpenReference),
        )
    };
    let badge =
        (m.author_kind == AuthorKind::Agent).then(|| agent_badge(t, format!("{key}-agent"), l));
    let header = (!m.grouped).then(|| {
        row()
            .key(format!("{key}-meta"))
            .gap(s.xs)
            .center_y()
            .child(typography::meta(t, size, meta.clone()))
            .children(badge)
    });
    let mut text = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .children(header)
        .child(body)
        .children(refs)
        .children(card)
        .child(row().key(format!("{key}-files")).gap(s.xxs).children(files));
    if m.mine {
        text = text
            .px(s.sm)
            .py(s.xs)
            .radius(t.layout.control_radius)
            .fill(surface::fill(t, Elevation::Flat));
    }
    let face = if m.grouped {
        row()
            .w(Avatar::default_side(t))
            .min_w(Avatar::default_side(t))
    } else {
        Avatar::new(m.author.as_str(), m.author.clone()).build(t)
    };
    let entry = row()
        .key(key.clone())
        .label(format!("{meta}: {}", m.body))
        .w_full()
        .gap(s.sm)
        .child(face)
        .child(text);
    let Some(day) = m.day.as_deref() else {
        return entry;
    };
    day_group(t, (&key, day), entry, size)
}

fn read(t: &Tokens, (m, l): (&MessageLine, Locale), size: SizeClass) -> El {
    let words = word(l, W::Read);
    row()
        .key(format!("line-{}-read", m.id.0))
        .role("status")
        .label(words)
        .w_full()
        .pl(t.layout.space.sm.mul_add(2.0, Avatar::default_side(t)))
        .child(typography::meta(t, size, words.to_owned()).a11y_hidden())
}

fn day_group(t: &Tokens, (key, day): (&str, &str), entry: El, size: SizeClass) -> El {
    let s = &t.layout.space;
    col()
        .key(format!("{key}-group"))
        .w_full()
        .gap(s.xs)
        .child(
            row()
                .key(format!("{key}-day"))
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(Divider::horizontal().build(t).grow(1.0))
                .child(typography::meta(t, size, day.to_owned()))
                .child(Divider::horizontal().build(t).grow(1.0)),
        )
        .child(entry)
}

pub(super) fn lines<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let earlier = thread.has_earlier.then(|| {
        let label = if thread.loading_earlier {
            word(l, W::LoadingEarlier)
        } else {
            word(l, W::LoadEarlier)
        };
        row()
            .key("thread-earlier-row")
            .w_full()
            .child(row().grow(1.0))
            .child(action(
                t,
                ("thread-earlier", label),
                (ButtonKind::Ghost, thread.loading_earlier),
                send,
                MessagesIntent::LoadEarlier,
                size,
            ))
            .child(row().grow(1.0))
    });
    col()
        .key("thread-lines")
        .w_full()
        .gap(s.md)
        .children(earlier)
        .children(thread.messages.iter().flat_map(|m| {
            let receipt = (m.read && m.mine).then(|| read(t, (m, l), size));
            std::iter::once(line(t, (m, l), send, size)).chain(receipt)
        }))
}
