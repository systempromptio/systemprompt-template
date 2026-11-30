//! The session header: the open session's title, run state and change
//! summary, across the top of the main surface over a hairline. Loading
//! draws the same row in placeholders (a title line about 40 percent wide and
//! the chips), so the reveal moves nothing; each state crossfades in on the
//! reflow token.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase, SessionHeader};
use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Transition, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::RollingText;

use super::motion::shared_title;
use super::{Dispatch, FrameIntent, SizeClass, hit_target, strings};

// Why: the share of the title slot the loading line takes, about the length
// of a typical session title, so the reveal reads as the same line filling.
const TITLE_SHARE: f32 = 0.4;

// Why: `session` is the id the frame's main area holds (`MainArea::Session`);
// the header model carries none, and the shared title id is derived from it.
pub fn session_header<S: 'static>(
    t: &Tokens,
    state: &HeaderState,
    session: &SessionId,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let body = match state {
        HeaderState::Loading => loading(t, size),
        HeaderState::Missing => missing(t, size, send),
        HeaderState::Ready(header) => ready(t, header, session, size),
    };
    let body = body
        .transition(Transition::opacity())
        .transition_motion(t.motion.reflow, t.motion.reflow);
    row()
        .key("session-header")
        .role("group")
        .label(strings::SESSION_HEADER)
        .w_full()
        .min_h(t.layout.row_tall.max(hit_target(t, size)))
        .px(s.md)
        .py(s.xs)
        .center_y()
        .border_sides([s.none, s.none, hairline(t), s.none], t.kit.c.border_muted)
        .child(body)
}

fn line(t: &Tokens, key: &'static str, size: SizeClass) -> El {
    let s = &t.layout.space;
    // Why: stacked on a compact width, each line takes the full width so a
    // long title is cut at the edge rather than centred past both edges.
    let base = if size.is_compact() {
        col()
    } else {
        row().center_y()
    };
    base.key(key).w_full().gap(s.sm).shrink().min_w(s.none)
}

fn loading(t: &Tokens, size: SizeClass) -> El {
    let k = &t.kit;
    let chip = |key: &str| {
        el().key(key.to_owned())
            .w(t.layout.row_tall + t.layout.space.lg)
            .h(k.ty.small.line_height)
            .radius(t.layout.radius_full)
            .fill(k.c.layer_02)
            .a11y_hidden()
    };
    line(t, "header-loading", size)
        .role("status")
        .label(strings::LOADING_SESSION)
        .busy(true)
        .child(
            title_slot(t)
                .child(
                    col().grow(TITLE_SHARE).child(
                        Skeleton::new("title-skeleton", strings::LOADING_SESSION)
                            .build(t)
                            .a11y_hidden(),
                    ),
                )
                .child(el().grow(1.0 - TITLE_SHARE)),
        )
        .child(
            row()
                .key("marks")
                .gap(t.layout.space.xs)
                .center_y()
                .child(chip("chip-0"))
                .child(chip("chip-1")),
        )
}

// Why: the slot the title and its loading line share, one title line tall,
// so loading and ready put the title in the same box.
fn title_slot(t: &Tokens) -> El {
    row()
        .key("title-slot")
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .min_h(t.kit.ty.body_medium.line_height)
        .center_y()
}

fn missing<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    line(t, "header-missing", size)
        .child(
            col()
                .key("missing-copy")
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(
                    text(strings::MISSING)
                        .key("missing-title")
                        .font(t.kit.ty.ui_medium)
                        .color(t.kit.c.text_base)
                        .truncate(),
                )
                .child(
                    text(strings::MISSING_BODY)
                        .key("missing-body")
                        .font(t.kit.ty.small)
                        .color(t.kit.c.text_muted)
                        .wrap()
                        .w_full(),
                ),
        )
        .child(
            ButtonProps::new("missing-new-session", strings::NEW_SESSION)
                .kind(ButtonKind::Primary)
                .view(t, move |state: &mut S| send(state, FrameIntent::NewSession)),
        )
}

fn ready(t: &Tokens, header: &SessionHeader, session: &SessionId, size: SizeClass) -> El {
    let k = &t.kit;
    let title = header.title.as_deref().unwrap_or(strings::UNTITLED);
    let mut marks = row().key("marks").gap(t.layout.space.xs).center_y();
    match header.run {
        RunPhase::Idle => {},
        RunPhase::Busy => {
            marks = marks.child(
                StatusDot::new("run", Tone::Accent, strings::RUNNING)
                    .pulse(true)
                    .build(t),
            )
        },
        RunPhase::Retry { attempt, .. } => {
            marks = marks.child(
                Badge::new(strings::attempt(attempt))
                    .tone(Tone::Warning)
                    .build(t),
            )
        },
    }
    let flags = [
        (header.failed, strings::FAILED, Tone::Danger),
        (header.reverted, strings::REVERTED, Tone::Info),
        (header.child, strings::SUBAGENT, Tone::Neutral),
    ];
    for (on, label, tone) in flags {
        if on {
            marks = marks.child(Badge::new(label).tone(tone).build(t));
        }
    }
    if header.changes.files > 0 {
        marks = marks.child(changes(t, header));
    }
    line(t, "header-ready", size)
        .child(
            title_slot(t).child(
                text(title.to_owned())
                    .key(format!("header-title-{}", session.as_ref()))
                    .role("heading")
                    .level(1)
                    .label(title)
                    .font(k.ty.body_medium)
                    .color(k.c.text_base)
                    .shrink()
                    .min_w(t.layout.space.none)
                    .truncate()
                    .matched(shared_title(session))
                    .matched_motion(t.motion.morph),
            ),
        )
        .child(marks)
}

fn changes(t: &Tokens, header: &SessionHeader) -> El {
    let k = &t.kit;
    let c = header.changes;
    let roll = |key: &str, words: String, ink| {
        RollingText::new(key, words)
            .font(k.ty.small_medium)
            .color(ink)
            .spring(t.motion.control)
            .build(k)
            .a11y_hidden()
    };
    let summary = format!(
        "{}, {} {}",
        strings::files(c.files),
        strings::added(c.additions),
        strings::removed(c.deletions)
    );
    row()
        .key("changes")
        .role("text")
        .label(format!("{}: {summary}", strings::CHANGES))
        .gap(t.layout.space.xs)
        .center_y()
        .child(roll(
            "changes-added",
            strings::added(c.additions),
            t.diff.added_fg,
        ))
        .child(roll(
            "changes-removed",
            strings::removed(c.deletions),
            t.diff.removed_fg,
        ))
        .child(roll(
            "changes-files",
            strings::files(c.files),
            k.c.text_muted,
        ))
}
