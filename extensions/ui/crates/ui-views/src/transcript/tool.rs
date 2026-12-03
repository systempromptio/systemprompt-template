//! A tool call's row: its state glyph, the tool's name, its subject in mono
//! (cut at its head when it is long, so the target at its tail stays; a
//! refused call's subject wraps whole) and the duration at the trailing edge
//! in tabular figures, on one line that is one target across the column and
//! opens the call in place; under it, when the call was refused or failed,
//! the rule that held it, the cause and the next step in words. A run of
//! consecutive calls reads as one group: one quiet fill, rounded at the run's
//! ends, with a hairline between rows.

use systemprompt_screens::transcript::{Outcome, Phase};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::motion::still;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::row::Ctx;
use super::rows::ToolRow;
use super::strings::errors::ErrorWords as E;
use super::strings::{self, TranscriptWords as W, explain};
use super::{RowRef, TranscriptIntent, body, tool_label};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Run {
    pub first: bool,
    pub last: bool,
}

// Why: the words and tone of a finished or refused call; every refusal
// names its cause and what to do next.
fn outcome(l: Locale, phase: &Phase) -> Option<(Tone, &'static str, String)> {
    let Phase::Failed(how) = phase else {
        return None;
    };
    Some(match how {
        Outcome::PolicyDenied(why) => (
            Tone::Warning,
            E::PolicyTitle.text(l),
            explain(
                super::error_strings::policy_reason(l, why),
                E::NextPolicy.text(l),
            ),
        ),
        Outcome::RuleDenied(why) => (
            Tone::Warning,
            W::RuleTitle.text(l),
            explain(why, W::NextRule.text(l)),
        ),
        Outcome::Rejected(feedback) => (
            Tone::Neutral,
            W::DeniedByYou.text(l),
            explain(
                feedback.as_deref().unwrap_or_default(),
                W::NextRejected.text(l),
            ),
        ),
        Outcome::Aborted => (Tone::Neutral, W::Stopped.text(l), String::new()),
        Outcome::Error(cause) => (
            Tone::Danger,
            W::FailedTool.text(l),
            explain(first_line(cause), W::NextTool.text(l)),
        ),
    })
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

fn mark(t: &Tokens, l: Locale, phase: &Phase) -> El {
    let k = &t.kit;
    match phase {
        Phase::Pending => StatusDot::new("tool-state", Tone::Neutral, W::Waiting.text(l)).build(t),
        // Why: still, in the running tone; the header's run dot is the
        // view's one running indicator.
        Phase::Running => StatusDot::new("tool-state", Tone::Info, W::Running.text(l)).build(t),
        Phase::Done => icon(&glyphs::CHECK_SMALL, t.icons.sm)
            .key("tool-state")
            .role("img")
            .label(W::Done.text(l))
            .color(k.c.icon_muted),
        Phase::Failed(_) => icon(&glyphs::CIRCLE_X, t.icons.sm)
            .key("tool-state")
            .role("img")
            .label(W::FailedTool.text(l))
            .color(k.c.danger.fg),
    }
}

// Why: a status label in the tone's own tint with no outline, so the
// warning of a refusal never reads as a focus ring.
fn tag(t: &Tokens, size: SizeClass, tone: Tone, words: &'static str) -> El {
    let c = tone.colors(t);
    let s = &t.layout.space;
    row()
        .key("tool-tag")
        .role("text")
        .label(words)
        .px(s.xs)
        .radius(t.kit.radius.xs)
        .fill(c.bg)
        .shrink()
        .min_w(s.none)
        .child(
            text(words)
                .font(TextRole::Meta.style(t, size))
                .color(c.fg)
                .truncate()
                .a11y_hidden(),
        )
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(crate) fn tool<S: 'static>(
    ctx: &Ctx<'_, S>,
    call: &ToolRow,
    run: Run,
    rule: Option<&str>,
) -> El {
    let Ctx {
        t,
        locale: l,
        key,
        open,
        size,
        send,
    } = *ctx;
    let k = &t.kit;
    let s = &t.layout.space;
    let summary = &call.summary;
    let tool_label::Label { main: name, server } = tool_label::of(call);
    let mut line = row()
        .key("tool-line")
        .w_full()
        .gap(if size.is_compact() { s.xs } else { s.sm })
        .center_y()
        .child(mark(t, l, &summary.phase))
        .child(
            text(name.clone())
                .key("tool-name")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .a11y_hidden(),
        );
    if let Some(server) = &server {
        line = line.child(
            text(server.clone())
                .key("tool-server")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    }
    let failure = outcome(l, &summary.phase);
    let refused = failure
        .as_ref()
        .is_some_and(|(tone, ..)| *tone == Tone::Warning);
    if let Some(subject) = &summary.subject {
        let el = text(subject.clone())
            .key("tool-subject")
            .font(TextRole::Mono.style(t, size))
            .color(k.c.text_muted)
            .shrink()
            .min_w(s.none)
            .a11y_hidden();
        if !refused {
            line = line.child(el.truncate_head());
        }
    }
    line = line.child(row().grow(1.0).min_w(s.none));
    if let Some((tone, title, _)) = &failure {
        line = line.child(tag(t, size, *tone, title));
    } else if let Some(ms) = summary.duration_ms {
        line = line.child(
            text(strings::duration(l, ms))
                .key("tool-duration")
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(k.c.text_muted),
        );
    }
    let glyph = if open {
        &glyphs::CHEVRON_DOWN
    } else {
        &glyphs::CARET_RIGHT
    };
    line = line.child(icon(glyph, t.icons.sm).color(k.c.icon_muted).a11y_hidden());
    let target = RowRef(key.to_owned());
    let spoken = [Some(&name), server.as_ref(), summary.subject.as_ref()]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    let header = line
        .key(format!("toggle-{key}"))
        .role("button")
        .label(strings::toggle(l, &spoken, open))
        .expanded(open)
        .focusable(true)
        .min_h(look::hit(t, size))
        .px(s.sm)
        .hover_fill(k.c.hover)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, TranscriptIntent::ToggleRow(target.clone())));
    let r = k.radius.md;
    let corners = [
        if run.first { r } else { s.none },
        if run.first { r } else { s.none },
        if run.last { r } else { s.none },
        if run.last { r } else { s.none },
    ];
    let mut el = col()
        .key("tool-group")
        .w_full()
        .gap(s.xxs)
        .fill(look::quiet_fill(t))
        .corners(corners)
        .child(still(header.corners(corners)));
    if !run.first {
        el = el.border_sides(
            [t.layout.hairline, s.none, s.none, s.none],
            k.c.border_muted,
        );
    }
    if let Some((tone, _, words)) = failure
        && !words.is_empty()
    {
        let ink = if tone == Tone::Danger {
            k.c.danger.fg
        } else {
            k.c.text_muted
        };
        // Why: the cause sits as far from the card's foot as the line sits
        // from its head, so the words never touch the edge.
        let mut cause = col()
            .key("tool-cause")
            .w_full()
            .px(s.sm)
            .pb(s.sm)
            .gap(s.xxs)
            .live_region(LiveRegion::Polite);
        // Why: a refused call's subject is the governed target, so it takes
        // a line of its own and wraps whole rather than being cut.
        if refused && let Some(subject) = &summary.subject {
            cause = cause.child(
                text(subject.clone())
                    .key("tool-subject")
                    .font(TextRole::Mono.style(t, size))
                    .color(k.c.text_base)
                    .wrap()
                    .w_full(),
            );
        }
        if let Some(rule) = rule {
            cause = cause.child(
                text(W::RuleHeld.say(l, &[("rule", rule)]))
                    .key("tool-rule")
                    .font(TextRole::Meta.style(t, size))
                    .color(k.c.text_base)
                    .wrap()
                    .w_full(),
            );
        }
        el = el.child(still(
            cause.child(
                text(words)
                    .key("tool-cause-words")
                    .font(TextRole::Meta.style(t, size))
                    .color(ink)
                    .wrap()
                    .w_full(),
            ),
        ));
    }
    if open {
        el = el.child(still(body::body::<S>(t, (l, size), key, call)));
    }
    // Why: the fold moves the group's height; what it holds lands at once.
    look::fold(t, el.clip_soft(s.none))
}
