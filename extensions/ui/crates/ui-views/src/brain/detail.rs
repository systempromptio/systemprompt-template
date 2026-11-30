//! The open fact as the inspector shows it: its statement as the heading
//! (flown from its row), where it came from and when (absolute here), its
//! fields and its revision timeline. Focus goes back to the row on close.

use systemprompt_harness::client::screen::brain::Load;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::facts::fact_key;
use super::model::{FactBody, FactOpen};
use super::{BrainIntent, Dispatch, strings};
use crate::drive::states::{StateWords, button, failed};
use crate::drive::{ago_words, touch_target};
use crate::look;

pub const FACT_DETAIL_KEY: &str = "brain-fact";
pub const FACT_HEADING_KEY: &str = "brain-fact-heading";

const BODY_LINES: usize = 3;

#[must_use]
pub fn fact_match(id: &str) -> String {
    format!("brain-fact/{id}")
}

pub fn fact_detail<S: 'static>(
    t: &Tokens,
    open: &FactOpen,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let heading = text(open.title.clone())
        .key(FACT_HEADING_KEY)
        .role("heading")
        .level(1)
        .font(t.headings.title)
        .color(k.c.text_base)
        .wrap()
        .focusable(true)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .matched(fact_match(open.id.as_str()))
        .matched_motion(t.motion.morph);
    let mut bar = row()
        .key("fact-header")
        .w_full()
        .min_h(t.layout.row_tall.max(touch_target(t, size)))
        .px(s.md)
        .py(s.xs)
        .gap(s.xs)
        .center_y()
        .child(col().grow(1.0).shrink().min_w(s.none).child(heading));
    // Why: at Compact the frame's pushed page leads with its own back
    // button; a second close would be two ways to do one thing.
    if !size.is_compact() {
        bar = bar.child(
            IconButtonProps::new("fact-close", &glyphs::CLOSE, strings::CLOSE_FACT)
                .kind(IconButtonKind::Ghost)
                .view(t, move |state: &mut S| send(state, BrainIntent::CloseFact)),
        );
    }
    let body = match &open.body {
        Load::Idle | Load::Loading => col()
            .key("fact-loading")
            .role("status")
            .label(strings::FACT_LOADING)
            .busy(true)
            .w_full()
            .child(
                Skeleton::new("fact-lines", strings::FACT_LOADING)
                    .lines(BODY_LINES)
                    .build(t)
                    .a11y_hidden(),
            ),
        Load::Failed(failure) => {
            let props = ButtonProps::new("fact-retry", strings::RETRY).kind(ButtonKind::Secondary);
            let retry = button(t, props, size, move |st: &mut S| {
                send(st, BrainIntent::RetryLoad);
            });
            let words = StateWords {
                key: "fact-failed",
                title: strings::FACT,
                cause: strings::failure(*failure),
                next: strings::next(*failure),
            };
            failed(t, &words, retry)
        },
        Load::Ready(body) => ready(t, body),
    };
    col()
        .key(FACT_DETAIL_KEY)
        .role("document")
        .label(open.title.clone())
        .w_full()
        .h_full()
        .min_h(s.none)
        .focus_return(fact_key(open.id.as_str()))
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            if ev.key != Key::Escape {
                return false;
            }
            send(state, BrainIntent::CloseFact);
            true
        })
        .child(bar)
        .child(
            col()
                .key("fact-scroll")
                .w_full()
                .grow(1.0)
                .min_h(s.none)
                .scroll(ScrollSpec::default())
                .px(s.md)
                .pb(s.md)
                .gap(s.lg)
                .child(body),
        )
}

fn pair(t: &Tokens, key: String, name: &str, value: &str) -> El {
    let k = &t.kit;
    row()
        .key(key)
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            text(name.to_owned())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_frac(0.35),
        )
        .child(
            text(value.to_owned())
                .font(k.ty.small)
                .color(k.c.text_base)
                .grow(1.0)
                .wrap(),
        )
}

fn heading(t: &Tokens, words: &str) -> El {
    text(words.to_owned())
        .role("heading")
        .level(2)
        .font(t.kit.ty.small_medium)
        .color(t.kit.c.text_muted)
}

fn ready(t: &Tokens, body: &FactBody) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let about = col()
        .key("fact-about")
        .w_full()
        .gap(s.xxs)
        .child(
            text(body.statement.clone())
                .font(t.headings.prose)
                .color(k.c.text_base)
                .wrap(),
        )
        .child(pair(
            t,
            "fact-source".to_owned(),
            strings::SOURCE,
            &body.source,
        ))
        .child(pair(
            t,
            "fact-recorded".to_owned(),
            strings::RECORDED,
            &body.when.absolute,
        ));
    let mut fields = col()
        .key("fact-fields")
        .w_full()
        .gap(s.xxs)
        .child(heading(t, strings::FIELDS));
    for (i, (name, value)) in body.fields.iter().enumerate() {
        fields = fields.child(pair(t, format!("field-{i}"), name, value));
    }
    let mut timeline = col()
        .key("fact-timeline")
        .role("list")
        .label(strings::TIMELINE)
        .w_full()
        .gap(s.xxs);
    if body.timeline.is_empty() {
        timeline = timeline.child(
            text(strings::NO_TIMELINE)
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    }
    for line in &body.timeline {
        timeline = timeline.child(
            row()
                .key(format!("revision-{}", line.id.as_str()))
                .role("listitem")
                .label(format!(
                    "{}, {}, {}",
                    line.change, line.by, line.when.absolute
                ))
                .w_full()
                .gap(s.sm)
                .child(
                    text(line.change.clone())
                        .font(k.ty.ui)
                        .color(k.c.text_base)
                        .a11y_hidden(),
                )
                .child(el().grow(1.0))
                .child(
                    // Why: in a narrow panel the name gives way, not the
                    // change it made.
                    text(line.by.clone())
                        .font(k.ty.small)
                        .color(k.c.text_muted)
                        .shrink()
                        .min_w(s.none)
                        .truncate()
                        .a11y_hidden(),
                )
                .child(
                    text(ago_words(line.when.ago_ms))
                        .font(look::tabular(k.ty.small))
                        .color(k.c.text_muted)
                        .a11y_hidden(),
                ),
        );
    }
    let mut all = col().w_full().gap(s.lg).child(about);
    if !body.fields.is_empty() {
        all = all.child(fields);
    }
    all.child(
        col()
            .w_full()
            .gap(s.xxs)
            .child(heading(t, strings::TIMELINE))
            .child(timeline),
    )
}
