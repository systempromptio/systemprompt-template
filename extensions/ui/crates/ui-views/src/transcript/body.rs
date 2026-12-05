//! What an opened tool call shows, with the kit's views: its input, its
//! output or a shell's exit, the change it made as a diff, and a todo list
//! as lines. Long output wraps, or scrolls sideways where the reader turned
//! wrapping off.

use systemprompt_models::session::transcript::{TodoLine, TodoProgress};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::rows::ToolRow;
use super::strings::TranscriptWords as W;
use systemprompt_ui_components::locale::{Catalogue, Locale};

fn section(t: &Tokens, size: SizeClass, key: &str, title: &'static str, child: El) -> El {
    let k = &t.kit;
    col()
        .key(key.to_owned())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            text(title)
                .key("section-title")
                .role("heading")
                .level(4)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted),
        )
        .child(child)
}

fn code<S: 'static>(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    key: String,
    source: &str,
    language: &str,
) -> El {
    CodeBlock::new(key, source.to_owned())
        .locale(l)
        .language(language)
        .size_class(size)
        .wrap(super::row::reading().wrap_code)
        .view(t, |_: &mut S| {})
}

fn todo(t: &Tokens, size: SizeClass, i: usize, line: &TodoLine) -> El {
    let k = &t.kit;
    let (glyph, ink) = match line.status {
        TodoProgress::Completed => (&glyphs::CHECK_SMALL, k.c.text_muted),
        TodoProgress::InProgress => (&glyphs::ARROW_RIGHT, k.c.text_base),
        _ => (&glyphs::DASH, k.c.text_base),
    };
    row()
        .key(format!("todo-{i}"))
        .gap(t.layout.space.xs)
        .center_y()
        .child(icon(glyph, t.icons.sm).color(k.c.icon_muted).a11y_hidden())
        .child(
            text(line.content.clone())
                .font(TextRole::Meta.style(t, size))
                .color(ink)
                .wrap(),
        )
}

pub(crate) fn body<S: 'static>(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    key: &str,
    call: &ToolRow,
) -> El {
    let s = &t.layout.space;
    let mut el = col()
        .key(format!("{key}-body"))
        .w_full()
        .gap(s.sm)
        .px(s.sm)
        .pb(s.sm);
    if !call.todos.is_empty() {
        el = el.child(
            col().key("todos").gap(s.xxs).children(
                call.todos
                    .iter()
                    .enumerate()
                    .map(|(i, line)| todo(t, size, i, line)),
            ),
        );
    }
    if call.input.trim() != "{}" && !call.input.trim().is_empty() {
        el = el.child(section(
            t,
            size,
            "input",
            W::Input.text(l),
            code::<S>(t, (l, size), format!("{key}-input"), &call.input, "json"),
        ));
    }
    if let Some(diff) = &call.diff {
        el = el.child(section(
            t,
            size,
            "diff",
            W::Changes.text(l),
            code::<S>(t, (l, size), format!("{key}-diff"), diff, "diff"),
        ));
    }
    if let Some(out) = call.output.as_deref().filter(|out| !out.trim().is_empty()) {
        let mut output = col().w_full().gap(s.xxs).child(code::<S>(
            t,
            (l, size),
            format!("{key}-output"),
            out,
            "text",
        ));
        if let Some(exit) = call.exit {
            let tone = if exit == 0 {
                ChipTone::Neutral
            } else {
                ChipTone::Danger
            };
            output = output.child(
                row().child(
                    Chip::new(
                        format!("{key}-exit"),
                        W::ExitCode.say(l, &[("code", &exit.to_string())]),
                    )
                    .tone(tone)
                    .build(t),
                ),
            );
        }
        el = el.child(section(t, size, "output", W::Output.text(l), output));
    }
    el
}
