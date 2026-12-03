//! The thread's composer: its draft, the attachments it carries and its send
//! and attach steps.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};

use super::common::action;
use super::strings::{BizWords as W, say, word};
use super::{MessagesHost, MessagesIntent, ThreadView};

pub(super) fn composer<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    draft: &TextEdit,
    host: MessagesHost<S>,
    size: SizeClass,
) -> El {
    let send = host.send;
    let chips = thread.attachments.iter().map(|a| {
        let id = a.id.clone();
        Chip::new(
            format!("message-attach-{}", a.id.0),
            say(l, W::RemoveAttachment, &[("name", a.name.as_str())]),
        )
        .tone(ChipTone::AccentSubtle)
        .on_press(move |s: &mut S| send(s, MessagesIntent::RemoveAttachment(id.clone())))
        .build(t)
    });
    let area = TextAreaProps::new("message-draft", word(l, W::ComposerLabel))
        .placeholder(say(l, W::ComposerTo, &[("name", thread.title.as_str())]))
        .grow(2, 8)
        .view_with::<S, _>(t, &t.kit, AreaDraft::new::<S>(draft, host.draft), |area| {
            area
        });
    let mut steps = Vec::new();
    if thread.can_attach {
        steps.push(action(
            t,
            ("message-attach-open", word(l, W::AttachOpen)),
            (ButtonKind::Ghost, thread.sending),
            send,
            MessagesIntent::AttachOpenDocument,
            size,
        ));
    }
    let label = if thread.sending {
        word(l, W::Sending)
    } else {
        word(l, W::Send)
    };
    steps.push(action(
        t,
        ("message-send", label),
        (ButtonKind::Primary, thread.sending),
        send,
        MessagesIntent::Send,
        size,
    ));
    col()
        .key("message-composer")
        .role("form")
        .label(word(l, W::ComposerLabel))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            row()
                .key("message-attachments")
                .gap(t.layout.space.xxs)
                .children(chips),
        )
        .child(area)
        .child(
            row()
                .key("message-steps")
                .gap(t.layout.space.xs)
                .children(steps),
        )
}
