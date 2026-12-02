//! The session header, drawn in the middle of the toolbar row: the open
//! session's title, its run state, and the change summary as a button that
//! opens the session's details in the working pane. Loading draws the title's
//! slot as one quiet line; a session that is gone says so in one muted line
//! beside New session. Every state lands at once; while a run is in flight the
//! title shimmers, the one running indicator the header draws; where the
//! signature moments are off a run dot pulses in its place. The header sits on
//! the window's ground: no fill of its own.

use crate::frame::strings::FrameWords;
use systemprompt_screens::session_header::{HeaderState, RunPhase, SessionHeader};
use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::work::{WorkIntent, WorkSubject};
use super::{Dispatch, FrameIntent, SizeClass, hit_target, strings};

/// What the header draws: core's header state, the id of the session the
/// frame's main area holds (`MainArea::Session`) and the language it speaks.
#[derive(Debug)]
pub struct HeaderParts<'a> {
    pub state: &'a HeaderState,
    pub session: &'a SessionId,
    pub locale: Locale,
}

pub fn session_header<S: 'static>(
    t: &Tokens,
    parts: &HeaderParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let locale = parts.locale;
    let line = row()
        .key("session-header")
        .role("group")
        .label(FrameWords::SessionHeader.text(locale))
        .w_full()
        .gap(s.sm)
        .center_y()
        .shrink()
        .min_w(s.none);
    match parts.state {
        HeaderState::Loading => line
            .role("status")
            .label(FrameWords::LoadingSession.text(locale))
            .busy(true)
            .child(muted(t, size, FrameWords::LoadingSession.text(locale))),
        // Why: at Compact the bar has room for the note alone; New session
        // is the drawer's first row there.
        HeaderState::Missing if size.is_compact() => {
            line.child(muted(t, size, FrameWords::Missing.text(locale)).grow(1.0))
        },
        HeaderState::Missing => line
            .child(muted(t, size, FrameWords::Missing.text(locale)).grow(1.0))
            .child(
                ButtonProps::new("missing-new-session", FrameWords::NewSession.text(locale))
                    .kind(ButtonKind::Secondary)
                    .view(t, move |state: &mut S| send(state, FrameIntent::NewSession)),
            ),
        HeaderState::Ready(header) => ready(t, line, (header, parts.session, locale), size, send),
    }
}

fn muted(t: &Tokens, size: SizeClass, words: &'static str) -> El {
    text(words)
        .key("header-note")
        .font(TextRole::Body.style(t, size))
        .color(t.kit.c.text_muted)
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
}

fn ready<S: 'static>(
    t: &Tokens,
    line: El,
    (header, session, locale): (&SessionHeader, &SessionId, Locale),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let title = header
        .title
        .as_deref()
        .unwrap_or_else(|| FrameWords::Untitled.text(locale));
    // Why: the title arrives from the Home row that opened it (Fluent's
    // connected animation, section 4.1).
    // Why: while a run is in flight the title carries the thinking shimmer
    // (S1) where the signature moments run: the one running indicator.
    let busy = matches!(header.run, RunPhase::Busy);
    let named = |el: El| {
        if busy {
            systemprompt_ui_components::effects::shimmer(t, el)
        } else {
            el
        }
    };
    let mut line = line.child(systemprompt_ui_components::motion::connected(
        t,
        named(
            text(title.to_owned())
                .key(format!("header-title-{}", session.as_ref()))
                .role("heading")
                .level(1)
                .label(title)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .shrink()
                .min_w(title_keeps(t, title, size))
                .truncate()
                .help_when_truncated(title),
        ),
        "header",
        session.as_ref(),
    ));
    match header.run {
        RunPhase::Idle => {},
        // Why: one running indicator per view. Where the signature moments
        // run it is the title's shimmer and no dot stands beside it; where
        // they do not (the CPU renderer, reduced transparency) it is this
        // dot's pulse, which Reduce Motion stills.
        RunPhase::Busy => {
            line = line
                .busy(true)
                .description(FrameWords::Running.text(locale));
            if !systemprompt_ui_components::effects::on() {
                line = line.child(
                    StatusDot::new("run", Tone::Info, FrameWords::Running.text(locale))
                        .pulse(true)
                        .build(t),
                );
            }
        },
        RunPhase::Retry { attempt, .. } => {
            line = line.child(pill(
                t,
                "run-retry",
                strings::attempt(locale, attempt),
                Tone::Warning,
                size,
            ));
        },
    }
    if header.failed {
        line = line.child(pill(
            t,
            "run-failed",
            FrameWords::Failed.text(locale).to_owned(),
            Tone::Danger,
            size,
        ));
    }
    // Why: at Compact the pane toggle in the same bar opens the same page,
    // so the summary leaves the row and the title keeps its room.
    if header.changes.files > 0 && !size.is_compact() {
        line = line.child(changes(t, (header, session, locale), size, send));
    }
    line
}

// Why: a quiet status chip: the tone's dot and its words in the tone's
// text on its subtle tint, no edge (native bar N5). The title keeps
// priority: its words narrow first, down to the dot alone, which still
// names the state in its tooltip, so the chip never cuts the title and
// never runs under the toolbar's trailing icons (N8).
fn pill(t: &Tokens, key: &'static str, words: String, tone: Tone, size: SizeClass) -> El {
    let s = &t.layout.space;
    let c = tone.colors(t);
    row()
        .key(key)
        .role("status")
        .label(words.clone())
        .help(words.clone())
        .px(s.xs)
        .py(s.xxs)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.radius_full)
        .fill(c.bg)
        .shrink()
        .min_w(s.sm + s.xs + s.xs)
        .child(
            StatusDot::new(format!("{key}-dot"), tone, words.clone())
                .build(t)
                .a11y_hidden(),
        )
        .child(
            text(words)
                .key("label")
                .font(TextRole::Caption.style(t, size))
                .color(c.fg)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
}

// Why: the title holds its own width, up to a few hit targets, before it
// narrows, so the chips beside it give way first; past that it narrows and
// is cut like any long title. A glyph's advance is at most about six
// tenths of its size, so the estimate never claims less than it draws.
fn title_keeps(t: &Tokens, title: &str, size: SizeClass) -> f32 {
    let font = TextRole::BodyStrong.style(t, size);
    let n = u16::try_from(title.chars().count()).map_or_else(|_| f32::from(u16::MAX), f32::from);
    (n * font.size * ADVANCE).min(hit_target(t, size) * TITLE_KEEPS)
}

const ADVANCE: f32 = 0.6;
// Why: a short title's width (two or three words at body size) before a
// long title is cut, so a narrow window still has room for the rest.
const TITLE_KEEPS: f32 = 4.0;

// Why: the change summary opens the session's details in the working pane:
// the lines added and removed in the diff's own inks, with the file count in
// its name and tooltip rather than in chrome.
fn changes<S: 'static>(
    t: &Tokens,
    (header, session, locale): (&SessionHeader, &SessionId, Locale),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let c = header.changes;
    let figure = |key: &'static str, words: String, ink| {
        text(words)
            .key(key)
            .font(crate::look::tabular(TextRole::Meta.style(t, size)))
            .color(ink)
            .a11y_hidden()
    };
    let summary = strings::changes(locale, c.files, c.additions, c.deletions);
    let details = FrameIntent::Work(WorkIntent::Open(WorkSubject::SessionDetails {
        session: session.clone(),
    }));
    let el = row()
        .key("changes")
        .role("button")
        .label(summary.clone())
        .description(FrameWords::OpenChanges.text(locale))
        .focusable(true)
        .min_h(hit_target(t, size))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, details.clone()))
        .child(figure(
            "changes-added",
            strings::added(c.additions),
            t.diff.added_fg,
        ))
        .child(figure(
            "changes-removed",
            strings::removed(c.deletions),
            t.diff.removed_fg,
        ));
    let el = k
        .interactive(el)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus);
    crate::look::tip(el, &summary, None)
}
