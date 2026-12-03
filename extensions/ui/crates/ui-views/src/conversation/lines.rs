//! A transcript's spoken lines: my messages as trailing bubbles and the
//! agent's prose as markdown in the body tier with code on its band, with
//! the one running pulse while a reply streams. A held press on either
//! opens the message's menu.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, PointerPress, TextStyle, Tx, col, row};
use systemprompt_ui_components::theme::rune_kit::{Markdown as KitMarkdown, MarkdownStyle};
use systemprompt_ui_components::typography::body;
use systemprompt_ui_components::{grouped, motion};
use systemprompt_ui_sections::conversation::{ConversationIntent as I, ConversationPort};

use super::Dispatch;
use super::strings::ConversationWords as W;

// Why: the share of the page's width my bubble may take.
const BUBBLE_SHARE: f32 = 0.8;

fn prose_style(t: &Tokens) -> MarkdownStyle {
    let p = &t.phone;
    let prose = t.headings.prose;
    let body = t.kit.ty.body;
    let leading = if prose.size > 0.0 {
        prose.line_height / prose.size
    } else {
        body.line_height / body.size
    };
    Markdown::style(t)
        .body_font(TextStyle {
            size: body.size,
            line_height: body.size * leading,
            ..prose
        })
        .text(p.text_body)
        .strong_color(p.text)
        .heading_color(p.text_strong)
        .muted(p.text_secondary)
        .inline_code_bg(p.inline_code)
        .inline_code_text(p.text)
        .code_block(p.code_band, p.code_band)
        .code_block_text(p.text)
        .code_block_radius(t.layout.control_radius)
}

fn menu<P: ConversationPort + 'static>(el: El, index: usize, send: Dispatch<P>) -> El {
    el.on_secondary_press(move |p: &mut P, _: PointerPress, _: &mut Tx| {
        send(p, I::OpenMessageMenu(index));
    })
}

pub(super) fn mine<P: ConversationPort + 'static>(
    t: &Tokens,
    locale: Locale,
    (index, width, size): (usize, f32, SizeClass),
    (words, at): (&str, Option<&str>),
    send: Dispatch<P>,
) -> El {
    let sp = &t.layout.space;
    let label = match at {
        Some(at) => W::YouAt.say(locale, &[("at", at), ("words", words)]),
        None => W::You.say(locale, &[("words", words)]),
    };
    let bubble = col()
        .key("bubble")
        .max_w(width * BUBBLE_SHARE)
        .px(sp.md)
        .py(sp.sm)
        .radius(t.kit.radius.xl)
        .fill(t.phone.user_bubble)
        .child(
            body(t, size, words.to_owned())
                .color(t.phone.text)
                .wrap()
                .a11y_hidden(),
        );
    row()
        .key(format!("line-{index}"))
        .w_full()
        .justify_end()
        .label(label)
        .child(motion::still(menu(bubble, index, send)))
}

pub(super) fn running(t: &Tokens, locale: Locale, reduced: bool) -> El {
    row()
        .key("streaming")
        .h(t.kit.ty.body.line_height)
        .center_y()
        .child(grouped::mark(
            t,
            "pulse",
            W::Writing.text(locale),
            t.phone.text_tertiary,
            !reduced,
        ))
}

// Why: the prose is selectable where it stands and its links open through
// the host; a streaming reply's words land at once inside the line.
pub(super) fn reply<P: ConversationPort + 'static>(
    t: &Tokens,
    locale: Locale,
    (index, reduced): (usize, bool),
    (words, complete): (&str, bool),
    (send, link): (Dispatch<P>, fn(&mut P, &str)),
) -> El {
    let mut el = col()
        .key(format!("line-{index}"))
        .w_full()
        .gap(t.layout.space.xs)
        .busy(!complete);
    if !words.is_empty() {
        let prose = KitMarkdown::new(words.to_owned())
            .style(prose_style(t))
            .streaming(!complete)
            .selectable(true)
            .on_link_tx(move |p: &mut P, url, _tx| link(p, url))
            .build(&t.kit)
            .key("prose")
            .w_full();
        el = el.child(motion::still(prose));
    }
    if !complete {
        el = el.child(motion::still(running(t, locale, reduced)));
    }
    menu(el, index, send)
}
