//! The chat drawn: Back and the title, the lines oldest first (the person's,
//! Cloud's, and progress notes as quiet captions), the reply streaming with
//! its latest note and Withdraw, the reason Cloud is not there with Try
//! again, and the follow-up field with Send.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::words::CloudChatWords as W;
use super::{
    CloudChatIntent, CloudChatLine, CloudChatLineKind, CloudChatModel, CloudChatPhase,
    CloudUnavailable,
};
use crate::governance::{muted_line, touch_height};

pub const CLOUD_CHAT_KEY: &str = "cloud-chat";

/// What the chat borrows from its host each frame: the follow-up field and
/// where presses go.
#[derive(Debug)]
pub struct CloudChatHost<'a, S> {
    pub draft: &'a TextEdit,
    pub draft_lens: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, CloudChatIntent),
}

fn press<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    disabled: bool,
    size: SizeClass,
    (send, intent): (fn(&mut S, CloudChatIntent), CloudChatIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled)
        .view(t, move |s: &mut S| send(s, intent))
        .min_h(touch_height(t, size))
}

fn line(t: &Tokens, at: &CloudChatLine, size: SizeClass, l: Locale) -> El {
    let key = format!("cloud-chat-line-{}", at.key);
    let (who, words) = match at.kind {
        CloudChatLineKind::Person => (W::You, typography::body(t, size, at.text.clone())),
        CloudChatLineKind::Reply => (W::Cloud, typography::body(t, size, at.text.clone())),
        CloudChatLineKind::Note => (W::Working, typography::caption(t, size, at.text.clone())),
        CloudChatLineKind::Withdrawn => {
            (W::You, typography::caption(t, size, W::Withdrawn.text(l)))
        },
    };
    let mut part = col()
        .key(key.clone())
        .role("group")
        .label(who.text(l))
        .w_full()
        .gap(t.layout.space.xxs);
    if matches!(
        at.kind,
        CloudChatLineKind::Person | CloudChatLineKind::Reply
    ) {
        part = part.child(typography::meta(t, size, who.text(l)).key(format!("{key}-who")));
    }
    part.child(words.key(format!("{key}-text")).wrap())
}

fn replying<S: 'static>(
    t: &Tokens,
    model: &CloudChatModel,
    size: SizeClass,
    send: fn(&mut S, CloudChatIntent),
) -> El {
    let l = model.locale;
    let mut part = col()
        .key("cloud-chat-replying")
        .role("group")
        .label(W::Working.text(l))
        .busy(true)
        .w_full()
        .gap(t.layout.space.xs)
        .live_region(LiveRegion::Polite);
    let note = model
        .note
        .clone()
        .unwrap_or_else(|| W::Working.text(l).to_owned());
    part = part.child(
        typography::caption(t, size, note)
            .key("cloud-chat-note")
            .wrap(),
    );
    if !model.live.is_empty() {
        part = part.child(
            typography::body(t, size, model.live.clone())
                .key("cloud-chat-live")
                .wrap(),
        );
    }
    part.child(press(
        t,
        (
            "cloud-chat-withdraw",
            W::Withdraw.text(l),
            ButtonKind::Ghost,
        ),
        false,
        size,
        (send, CloudChatIntent::Withdraw),
    ))
}

const fn reason(why: CloudUnavailable) -> W {
    match why {
        CloudUnavailable::Refused => W::Refused,
        CloudUnavailable::Unpaid => W::Unpaid,
        CloudUnavailable::Revoked => W::Revoked,
        CloudUnavailable::Unreachable => W::Unreachable,
        CloudUnavailable::Withheld => W::Withheld,
    }
}

fn notice<S: 'static>(
    t: &Tokens,
    model: &CloudChatModel,
    size: SizeClass,
    send: fn(&mut S, CloudChatIntent),
) -> Option<El> {
    let l = model.locale;
    let said = match model.phase {
        CloudChatPhase::Waiting { attempt } => {
            W::Waiting.say(l, &[("attempt", &attempt.to_string())])
        },
        CloudChatPhase::Unavailable(why) => {
            format!("{} {}", W::Unavailable.text(l), reason(why).text(l))
        },
        CloudChatPhase::Stranded => W::Stranded.text(l).to_owned(),
        CloudChatPhase::Gone => W::Gone.text(l).to_owned(),
        _ => return None,
    };
    let mut part = col()
        .key("cloud-chat-notice")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            InlineNotice::new("cloud-chat-reason", said)
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
        );
    if matches!(
        model.phase,
        CloudChatPhase::Unavailable(_) | CloudChatPhase::Stranded
    ) {
        part = part.child(press(
            t,
            (
                "cloud-chat-retry",
                W::TryAgain.text(l),
                ButtonKind::Secondary,
            ),
            false,
            size,
            (send, CloudChatIntent::Retry),
        ));
    }
    Some(part)
}

fn composer<S: 'static>(
    t: &Tokens,
    model: &CloudChatModel,
    host: &CloudChatHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let open = matches!(
        model.phase,
        CloudChatPhase::Ready | CloudChatPhase::Stranded
    );
    let field = TextFieldProps::new("cloud-chat-draft", W::Draft.text(l))
        .placeholder(W::DraftHint.text(l))
        .disabled(!open)
        .view(t, host.draft, host.draft_lens);
    let empty = host.draft.text.trim().is_empty();
    col()
        .key("cloud-chat-composer")
        .w_full()
        .gap(t.layout.space.xs)
        .child(field)
        .child(
            row()
                .key("cloud-chat-composer-actions")
                .w_full()
                .justify_end()
                .child(press(
                    t,
                    ("cloud-chat-send", W::Send.text(l), ButtonKind::Primary),
                    empty || !open,
                    size,
                    (host.send, CloudChatIntent::Send),
                )),
        )
}

#[must_use]
pub fn cloud_chat<S: 'static>(
    t: &'static Tokens,
    model: &CloudChatModel,
    host: &CloudChatHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    let title = if model.title.is_empty() {
        W::Title.text(l).to_owned()
    } else {
        model.title.clone()
    };
    let head = row()
        .key("cloud-chat-head")
        .w_full()
        .gap(s.sm)
        .center_y()
        .flex_wrap()
        .child(press(
            t,
            ("cloud-chat-back", W::Back.text(l), ButtonKind::Ghost),
            false,
            size,
            (host.send, CloudChatIntent::Back),
        ))
        .child(
            typography::section_title(t, size, title.clone())
                .key("cloud-chat-heading")
                .role("heading")
                .label(title.clone())
                .level(1)
                .focusable(true)
                .grow(1.0),
        );
    let mut body = col()
        .key(CLOUD_CHAT_KEY)
        .role("region")
        .label(title)
        .busy(model.phase == CloudChatPhase::Loading)
        .w_full()
        .gap(s.md)
        .px(s.md)
        .py(s.md)
        .child(head);
    if model.phase == CloudChatPhase::Loading {
        return body.child(muted_line(
            t,
            "cloud-chat-loading",
            W::Loading.text(l),
            size,
        ));
    }
    if model.lines.is_empty() && model.phase != CloudChatPhase::Replying {
        body = body.child(muted_line(t, "cloud-chat-empty", W::Empty.text(l), size));
    }
    body = body.child(
        col()
            .key("cloud-chat-lines")
            .w_full()
            .gap(s.sm)
            .children(model.lines.iter().map(|at| line(t, at, size, l))),
    );
    if model.phase == CloudChatPhase::Replying {
        body = body.child(replying(t, model, size, host.send));
    }
    body.children(notice(t, model, size, host.send))
        .child(composer(t, model, host, size))
}
