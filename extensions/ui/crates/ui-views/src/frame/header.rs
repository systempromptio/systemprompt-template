//! The session header: the open session's title, its run state, the change
//! summary as a button that opens the details panel, and the model chip, on
//! one line at every size across the top of the main surface over a
//! hairline. Loading
//! draws the same row in placeholders (a title line about 40 percent wide and
//! the chips), so the reveal moves nothing; each state crossfades in on the
//! reflow token.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase, SessionHeader};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Transition, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::RollingText;
use systemprompt_ui_components::typography::TextRole;

use super::motion::shared_title;
use super::{Dispatch, FrameIntent, SizeClass, hit_target, strings};

// Why: the share of the title slot the loading line takes, about the length
// of a typical session title, so the reveal reads as the same line filling.
const TITLE_SHARE: f32 = 0.4;

/// What the header draws: core's header state, the id the frame's main area
/// holds (`MainArea::Session`; the header model carries none, and the shared
/// title id is derived from it) and the model the session talks to, if any.
pub struct HeaderParts<'a> {
    pub state: &'a HeaderState,
    pub session: &'a SessionId,
    pub model: Option<&'a str>,
}

pub fn session_header<S: 'static>(
    t: &Tokens,
    parts: &HeaderParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let body = match parts.state {
        HeaderState::Loading => loading(t, size),
        HeaderState::Missing => missing(t, size, send),
        HeaderState::Ready(header) => ready(t, header, parts, size, send),
    };
    let body = body
        .transition(Transition::opacity())
        .transition_motion(t.motion.reflow, t.motion.reflow);
    slot(t, size)
        .role("group")
        .label(strings::SESSION_HEADER)
        .px(if size.is_compact() {
            super::reading::phone_gutter(t)
        } else {
            s.md
        })
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            t.kit.c.border_muted,
        )
        .child(body)
}

// Why: the header's box, which the frame keeps on the home page too (empty
// and unruled), so opening a session fills it rather than pushing the
// reading column down under a composer in flight.
pub(super) fn slot(t: &Tokens, size: SizeClass) -> El {
    row()
        .key("session-header")
        .w_full()
        .min_h(t.layout.row_tall.max(hit_target(t, size)))
        .py(t.layout.space.xs)
        .center_y()
}

// Why: one line at every size; the title gives way first, cut at its end.
fn line(t: &Tokens, key: &'static str) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .gap(s.sm)
        .center_y()
        .shrink()
        .min_w(s.none)
}

fn loading(t: &Tokens, size: SizeClass) -> El {
    let k = &t.kit;
    let chip = |key: &str| {
        el().key(key.to_owned())
            .w(t.layout.row_tall + t.layout.space.lg)
            .h(TextRole::Meta.style(t, size).line_height)
            .radius(t.layout.radius_full)
            .fill(k.c.layer_02)
            .a11y_hidden()
    };
    line(t, "header-loading")
        .role("status")
        .label(strings::LOADING_SESSION)
        .busy(true)
        .child(
            title_slot(t, size)
                .child(
                    col().grow(TITLE_SHARE).child(
                        Skeleton::new("title-skeleton", strings::LOADING_SESSION)
                            .over(systemprompt_ui_components::surface::fill(
                                t,
                                systemprompt_ui_components::surface::Elevation::Raised,
                            ))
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
fn title_slot(t: &Tokens, size: SizeClass) -> El {
    row()
        .key("title-slot")
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .min_h(TextRole::ItemTitle.style(t, size).line_height)
        .center_y()
}

fn missing<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    line(t, "header-missing")
        .child(
            col()
                .key("missing-copy")
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(
                    text(strings::MISSING)
                        .key("missing-title")
                        .font(TextRole::BodyStrong.style(t, size))
                        .color(t.kit.c.text_base)
                        .truncate(),
                )
                .child(
                    text(strings::MISSING_BODY)
                        .key("missing-body")
                        .font(TextRole::Meta.style(t, size))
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

fn ready<S: 'static>(
    t: &Tokens,
    header: &SessionHeader,
    parts: &HeaderParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let session = parts.session;
    let k = &t.kit;
    let title = header.title.as_deref().unwrap_or(strings::UNTITLED);
    let mut marks = row().key("marks").gap(t.layout.space.xs).center_y();
    match header.run {
        RunPhase::Idle => {},
        RunPhase::Busy => {
            marks = marks.child(
                StatusDot::new("run", Tone::Info, strings::RUNNING)
                    .pulse(true)
                    .build(t),
            )
        },
        RunPhase::Retry { attempt, .. } => {
            marks = marks.child(
                Chip::new("run-retry", strings::attempt(attempt))
                    .tone(ChipTone::Warning)
                    .size_class(size)
                    .build(t),
            )
        },
    }
    let flags = [
        (header.failed, strings::FAILED, ChipTone::Danger),
        (header.reverted, strings::REVERTED, ChipTone::Info),
        (header.child, strings::SUBAGENT, ChipTone::Neutral),
    ];
    for (on, label, tone) in flags {
        if on {
            marks = marks.child(Chip::new(label, label).tone(tone).size_class(size).build(t));
        }
    }
    if header.changes.files > 0 {
        marks = marks.child(changes(t, header, size, send));
    }
    // Why: a phone's composer already names the model, and its header line
    // has room for the title and the changes only.
    if let Some(name) = parts.model.filter(|_| !size.is_compact()) {
        marks = marks.child(
            Chip::new("header-model", name.to_owned())
                .size_class(size)
                .build(t)
                .key("header-model")
                .label(strings::model(name)),
        );
    }
    line(t, "header-ready")
        .child(
            title_slot(t, size).child(
                text(title.to_owned())
                    .key(format!("header-title-{}", session.as_ref()))
                    .role("heading")
                    .level(1)
                    .label(title)
                    .font(TextRole::ItemTitle.style(t, size))
                    .color(k.c.text_base)
                    .shrink()
                    .min_w(t.layout.space.none)
                    .truncate()
                    .matched(shared_title(session))
                    .matched_motion(crate::signin::flight(t)),
            ),
        )
        .child(marks)
}

fn changes<S: 'static>(
    t: &Tokens,
    header: &SessionHeader,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let c = header.changes;
    let roll = |key: &str, words: String, ink| {
        RollingText::new(key, words)
            .font(TextRole::Meta.style(t, size))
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
    let s = &t.layout.space;
    let el = row()
        .key("changes")
        .role("button")
        .label(format!("{}: {summary}", strings::CHANGES))
        .description(strings::OPEN_CHANGES)
        .focusable(true)
        .min_h(hit_target(t, size))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(k.radius.sm)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, FrameIntent::ToggleInspector))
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
        ));
    k.interactive(el)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}
