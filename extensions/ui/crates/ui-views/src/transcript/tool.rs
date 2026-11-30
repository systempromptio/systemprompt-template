//! A tool call's row: its state glyph, the tool's name, its subject in mono
//! (a path cut in the middle so both ends stay) and the duration at the
//! trailing edge in tabular figures, on one line that opens the call in
//! place; under it, when the call was refused or failed, the cause and the
//! next step in words. A run of consecutive calls reads as one group: one
//! quiet fill, rounded at the run's ends, with a hairline between rows.

use systemprompt_harness::client::screen::transcript::{Outcome, Phase};
use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::row::Ctx;
use super::rows::ToolRow;
use super::{RowRef, TranscriptIntent, body, strings};
use crate::look;

/// Where a row sits in its run of consecutive tool calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    pub first: bool,
    pub last: bool,
}

// Why: the words and tone of a finished or refused call; every refusal
// names its cause and what to do next.
fn outcome(phase: &Phase) -> Option<(Tone, &'static str, String)> {
    let Phase::Failed(how) = phase else {
        return None;
    };
    Some(match how {
        Outcome::PolicyDenied(why) => (
            Tone::Warning,
            strings::POLICY_TITLE,
            strings::explain(why, strings::NEXT_POLICY),
        ),
        Outcome::RuleDenied(why) => (
            Tone::Warning,
            strings::RULE_TITLE,
            strings::explain(why, strings::NEXT_RULE),
        ),
        Outcome::Rejected(feedback) => (
            Tone::Neutral,
            strings::DENIED_BY_YOU,
            strings::explain(
                feedback.as_deref().unwrap_or_default(),
                strings::NEXT_REJECTED,
            ),
        ),
        Outcome::Aborted => (Tone::Neutral, strings::STOPPED, String::new()),
        Outcome::Error(cause) => (
            Tone::Danger,
            strings::FAILED_TOOL,
            strings::explain(first_line(cause), strings::NEXT_TOOL),
        ),
    })
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

fn mark(t: &Tokens, phase: &Phase) -> El {
    let k = &t.kit;
    match phase {
        Phase::Pending => StatusDot::new("tool-state", Tone::Neutral, strings::WAITING).build(t),
        Phase::Running => StatusDot::new("tool-state", Tone::Accent, strings::RUNNING)
            .pulse(true)
            .build(t),
        Phase::Done => icon(&glyphs::CHECK_SMALL, t.icons.sm)
            .key("tool-state")
            .role("img")
            .label(strings::DONE)
            .color(k.c.icon_muted),
        Phase::Failed(_) => icon(&glyphs::CIRCLE_X, t.icons.sm)
            .key("tool-state")
            .role("img")
            .label(strings::FAILED_TOOL)
            .color(k.c.danger.fg),
    }
}

pub fn tool<S: 'static>(ctx: &Ctx<'_, S>, call: &ToolRow, run: Run) -> El {
    let Ctx {
        t,
        key,
        open,
        size,
        send,
    } = *ctx;
    let k = &t.kit;
    let s = &t.layout.space;
    let summary = &call.summary;
    // Why: the tool's name, then its subject; a title the tool gave is shown
    // only when it says something the subject does not.
    let name = match (&summary.title, &summary.subject) {
        (Some(title), Some(subject)) if title != subject => format!("{} {title}", summary.name),
        (Some(title), None) => format!("{} {title}", summary.name),
        _ => summary.name.clone(),
    };
    let mut line = row()
        .key("tool-line")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(mark(t, &summary.phase))
        .child(
            text(name.clone())
                .key("tool-name")
                .font(k.ty.small_medium)
                .color(k.c.text_base)
                .a11y_hidden(),
        );
    if let Some(subject) = &summary.subject {
        line = line.child(
            text(subject.clone())
                .key("tool-subject")
                .font(k.ty.mono)
                .color(k.c.text_muted)
                .truncate_middle()
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        );
    }
    line = line.child(row().grow(1.0));
    let failure = outcome(&summary.phase);
    if let Some((tone, title, _)) = &failure {
        line = line.child(Badge::new(*title).tone(*tone).build(t));
    } else if let Some(ms) = summary.duration_ms {
        line = line.child(
            text(strings::duration(ms))
                .key("tool-duration")
                .font(look::tabular(k.ty.small))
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
    let subject = summary.subject.as_deref().unwrap_or_default();
    let header = line
        .key(format!("toggle-{key}"))
        .role("button")
        .label(strings::toggle(&format!("{name} {subject}"), open))
        .expanded(open)
        .focusable(true)
        .min_h(size.hit_target(t))
        .px(s.sm)
        .hover_fill(k.c.hover)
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
        .child(motion::pressable(t, header.corners(corners)));
    if !run.first {
        el = el.border_sides([hairline(t), s.none, s.none, s.none], k.c.border_muted);
    }
    if let Some((tone, _, words)) = failure
        && !words.is_empty()
    {
        let ink = if tone == Tone::Danger {
            k.c.danger.fg
        } else {
            k.c.text_muted
        };
        el = el.child(
            text(words)
                .key("tool-cause")
                .font(k.ty.small)
                .color(ink)
                .wrap()
                .w_full()
                .px(s.sm)
                .live_region(LiveRegion::Polite),
        );
    }
    if open {
        el = el.child(body::body::<S>(t, key, call));
    }
    motion::disclosure(t, el.clip_soft(s.none))
}
