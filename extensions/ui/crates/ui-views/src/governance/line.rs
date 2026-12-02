//! The live governance line: one quiet row for the session header, the
//! sidebar foot and the settings account section: a status dot for the sync
//! state, the instance and the sync words, at every size. Where the policy
//! comes from, its scope and the last decision are in the line's label and
//! in the inspector's detail, not drawn in the chrome. The whole line is one
//! polite live region with one label, so a sync that starts, lands or fails
//! is read once. A failure adds the fix it asks for.

use systemprompt_screens::governance::{Fix, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::typography;

use super::strings::{self, GovernanceWords as W};
use super::{Dispatch, GovernanceIntent, LiveLine, touch_height};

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

#[must_use]
pub fn line_label(line: &LiveLine) -> String {
    let l = line.locale;
    let mut label = format!(
        "{}: {}, {}, {}",
        strings::word(l, W::Line),
        strings::instance(&line.instance),
        strings::source_in(l, line.policy),
        line.scope
    );
    if let Some(last) = &line.last {
        label = format!("{label}, {}", strings::last_decision(l, last));
    }
    format!("{label}, {}", strings::sync_label(l, line.sync))
}

pub fn live_line<S: 'static>(
    t: &Tokens,
    line: &LiveLine,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let l = line.locale;
    let name = strings::instance(&line.instance);
    let words = strings::sync(l, line.sync);
    let ink = if line.sync.failure().is_some() {
        Tone::Danger.colors(t).fg
    } else {
        k.c.text_muted
    };
    let instance = row()
        .key("governance-instance")
        .role("button")
        .label(format!("{}: {name}", strings::word(l, W::Instance)))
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
        .child(
            StatusDot::new("governance-dot", tone(line.sync), words.clone())
                .pulse(line.sync.live())
                .build(t)
                .a11y_hidden(),
        )
        .child(instance);
    el = el.child(
        typography::meta(t, size, words)
            .key("governance-sync")
            .color(ink)
            .shrink()
            .min_w(s.none)
            .truncate()
            .a11y_hidden(),
    );
    if let Some(remedy) = remedy(line.sync) {
        el = el.child(row().grow(1.0)).child(
            ButtonProps::new("governance-fix", strings::fix(l, remedy))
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
