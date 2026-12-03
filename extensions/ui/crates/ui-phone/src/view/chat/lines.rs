//! The transcript's lines: my messages as trailing bubbles, the agent's
//! prose as markdown in the body tier with code on its band, a run of tool
//! calls folded into one disclosure row, and the one running pulse while a
//! reply streams (still under reduced motion). A line that arrives while the
//! conversation is on screen enters once; what was there when it opened
//! lands with the page.

use systemprompt_ui_components::grouped::{self, glyphs};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextStyle, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{Markdown as KitMarkdown, MarkdownStyle};

use super::super::Ctx;
use crate::clock::absolute;
use crate::model::ChatLine;
use crate::state::PhoneState;

const BUBBLE_SHARE: f32 = 0.8;

// Why: only a line newer than the conversation's last snapshot enters; its
// content lands at once inside it, so a streaming reply never fades.
fn entering(c: &Ctx<'_>, s: &PhoneState, index: usize, line: El) -> El {
    if index >= s.chat.settled {
        motion::entrance(c.t, line)
    } else {
        line
    }
}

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

fn mine(
    c: &Ctx<'_>,
    s: &PhoneState,
    index: usize,
    words: &str,
    at: Option<chrono::DateTime<chrono::Utc>>,
) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    row()
        .key(format!("line-{index}"))
        .w_full()
        .justify_end()
        .label(at.map_or_else(
            || format!("You: {words}"),
            |at| format!("You, {}: {words}", absolute(at)),
        ))
        .child(motion::still(
            col()
                .key("bubble")
                .max_w(s.viewport.0 * BUBBLE_SHARE)
                .px(sp.md)
                .py(sp.sm)
                .radius(t.kit.radius.xl)
                .fill(t.phone.user_bubble)
                .child(
                    text(words.to_owned())
                        .font(t.kit.ty.body)
                        .color(t.phone.text)
                        .wrap()
                        .a11y_hidden(),
                ),
        ))
}

fn running(c: &Ctx<'_>) -> El {
    let t = c.t;
    row()
        .key("streaming")
        .h(t.kit.ty.body.line_height)
        .center_y()
        .child(grouped::mark(
            t,
            "pulse",
            "Writing a reply",
            t.phone.text_tertiary,
            !c.reduced,
        ))
}

fn reply(c: &Ctx<'_>, index: usize, words: &str, complete: bool) -> El {
    let mut el = col()
        .key(format!("line-{index}"))
        .w_full()
        .gap(c.t.layout.space.xs)
        .busy(!complete);
    if !words.is_empty() {
        el = el.child(motion::still(
            KitMarkdown::new(words.to_owned())
                .style(prose_style(c.t))
                .streaming(!complete)
                .selectable(true)
                .on_link_tx(|s: &mut PhoneState, url, _tx| s.platform().open_url(url))
                .build(&c.t.kit)
                .key("prose")
                .w_full(),
        ));
    }
    if !complete {
        el = el.child(motion::still(running(c)));
    }
    el
}

fn tools_words(group: &[(&str, bool)]) -> String {
    let busy = group.iter().rev().find(|(_, finished)| !finished);
    match (group, busy) {
        (_, Some((name, _))) => format!("Running {name}"),
        ([(name, _)], None) => format!("Used {name}"),
        (all, None) => format!("Used {} tools", all.len()),
    }
}

fn tools(c: &Ctx<'_>, s: &PhoneState, start: usize, group: &[(&str, bool)]) -> El {
    let t = c.t;
    let p = &t.phone;
    let sp = &t.layout.space;
    let words = tools_words(group);
    let open = s.chat.tools_open.contains(&start);
    let folds = group.len() > 1;
    let glyph = if open {
        t.kit.glyph.chevron_down
    } else {
        &glyphs::CHEVRON_RIGHT
    };
    let mut head = row()
        .key(format!("tools-{start}"))
        .label(words.clone())
        .min_h(c.size.hit_target(t))
        .gap(sp.xxs)
        .center_y()
        .child(
            text(words)
                .font(t.kit.ty.ui)
                .color(p.text_tertiary)
                .a11y_hidden(),
        );
    if folds {
        head = head
            .child(icon(glyph, t.icons.sm).color(p.text_tertiary).a11y_hidden())
            .role("button")
            .expanded(open)
            .focusable(true)
            .on_press(move |s: &mut PhoneState| {
                if let Some(at) = s.chat.tools_open.iter().position(|i| *i == start) {
                    s.chat.tools_open.remove(at);
                } else {
                    s.chat.tools_open.push(start);
                }
            });
        head = motion::pressable(t, systemprompt_ui_components::focus::ring(t, head));
    } else {
        head = head.role("text");
    }
    let mut el = col().key(format!("line-{start}")).w_full().child(head);
    if folds && open {
        el = el.child(motion::still(
            col()
                .key("tools-list")
                .w_full()
                .pl(sp.sm)
                .pb(sp.xs)
                .gap(sp.xxs)
                .children(group.iter().enumerate().map(|(i, (name, finished))| {
                    let state = if *finished { "done" } else { "running" };
                    text((*name).to_owned())
                        .key(format!("tool-{i}"))
                        .label(format!("{name}, {state}"))
                        .font(t.kit.ty.mono)
                        .color(p.text_secondary)
                })),
        ));
    }
    motion::disclosure(t, el)
}

pub(super) fn transcript(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let lines = &s.chat.lines;
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        match &lines[i] {
            ChatLine::Me { text, at } => out.push(entering(c, s, i, mine(c, s, i, text, *at))),
            ChatLine::Agent { text, complete } => {
                out.push(entering(c, s, i, reply(c, i, text, *complete)));
            },
            ChatLine::Tool { .. } => {
                let start = i;
                let mut group = Vec::new();
                while let Some(ChatLine::Tool { name, finished }) = lines.get(i) {
                    group.push((name.as_str(), *finished));
                    i += 1;
                }
                out.push(tools(c, s, start, &group));
                continue;
            },
        }
        i += 1;
    }
    out
}
