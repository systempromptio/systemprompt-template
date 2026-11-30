//! The live governance line: one calm row for the session header, the
//! sidebar foot and the settings account section. A status dot for the sync
//! state, the instance, where the policy comes from, the scope it governs,
//! the last decision it took and the sync words with their age rolling as it
//! grows. The whole line is one polite live region with one label, so a sync
//! that starts, lands or fails is read once. A failure adds the fix it asks
//! for. At Compact the line keeps the dot, the instance and the sync words:
//! the rest is the inspector's detail, opened as a sheet.

use systemprompt_harness::client::screen::governance::{Fix, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::theme::rune_kit::RollingText;
use systemprompt_ui_components::typography::{self, TextRole};

use super::{Dispatch, GovernanceIntent, LiveLine, strings, touch_height};

pub const LIVE_LINE_KEY: &str = "governance-line";

const fn tone(line: SyncLine) -> Tone {
    match line {
        SyncLine::Synced { .. } => Tone::Success,
        SyncLine::Syncing | SyncLine::Waiting => Tone::Info,
        SyncLine::Failed { .. } => Tone::Danger,
        SyncLine::SignedOut | SyncLine::Inactive | SyncLine::NoSync => Tone::Neutral,
    }
}

// Why: waiting out an outage is a retry the person can ask for now.
fn remedy(line: SyncLine) -> Option<Fix> {
    line.failure().map(|kind| match fix(kind) {
        Fix::Wait => Fix::SyncNow,
        other => other,
    })
}

// Why: each part of the line gives up width before the sync words do, so a
// narrow header truncates the detail and never the state.
fn part(t: &Tokens, size: SizeClass, key: &str, words: String) -> El {
    typography::meta(t, size, words)
        .key(key.to_owned())
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
        .a11y_hidden()
}

fn dot_sep(t: &Tokens, size: SizeClass, key: &str) -> El {
    typography::meta(t, size, strings::SEPARATOR)
        .key(key.to_owned())
        .a11y_hidden()
}

#[must_use]
pub fn line_label(line: &LiveLine) -> String {
    let mut label = format!(
        "{}: {}, {}, {}",
        strings::LINE,
        strings::instance(&line.instance),
        strings::source(line.policy),
        line.scope
    );
    if let Some(last) = &line.last {
        label = format!("{label}, {}", strings::last_decision(last));
    }
    format!("{label}, {}", strings::sync_label(line.sync))
}

pub fn live_line<S: 'static>(
    t: &Tokens,
    line: &LiveLine,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let name = strings::instance(&line.instance);
    let words = strings::sync(line.sync);
    let ink = if line.sync.failure().is_some() {
        Tone::Danger.colors(t).fg
    } else {
        k.c.text_muted
    };
    let instance = row()
        .key("governance-instance")
        .role("button")
        .label(format!("{}: {name}", strings::INSTANCE))
        .focusable(true)
        .min_h(touch_height(t, size))
        .shrink()
        .min_w(s.none)
        .center_y()
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenInstance))
        .child(
            typography::body_strong(t, size, name)
                .key("governance-instance-name")
                .truncate()
                .a11y_hidden(),
        );
    let mut el = row()
        .key(LIVE_LINE_KEY)
        .role("status")
        .label(line_label(line))
        .live_region(LiveRegion::Polite)
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.xs)
        .center_y()
        .motion(t.motion.control)
        .child(
            StatusDot::new("governance-dot", tone(line.sync), words.clone())
                .pulse(line.sync.live())
                .build(t)
                .a11y_hidden(),
        )
        .child(instance);
    if !size.is_compact() {
        el = el
            .child(dot_sep(t, size, "governance-sep-policy"))
            .child(part(
                t,
                size,
                "governance-policy",
                strings::source(line.policy).to_owned(),
            ))
            .child(dot_sep(t, size, "governance-sep-scope"))
            .child(part(t, size, "governance-scope", line.scope.clone()));
        if let Some(last) = &line.last {
            el = el
                .child(dot_sep(t, size, "governance-sep-last"))
                .child(part(
                    t,
                    size,
                    "governance-last",
                    strings::last_decision(last),
                ));
        }
    }
    el = el.child(dot_sep(t, size, "governance-sep-sync")).child(
        RollingText::new("governance-sync", words)
            .font(TextRole::Meta.style(t, size))
            .color(ink)
            .spring(t.motion.control)
            .build(k)
            .a11y_hidden(),
    );
    if let Some(remedy) = remedy(line.sync) {
        el = el.child(row().grow(1.0)).child(
            ButtonProps::new("governance-fix", strings::fix(remedy))
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, GovernanceIntent::FixSync(remedy));
                })
                .min_h(touch_height(t, size)),
        );
    }
    el
}
