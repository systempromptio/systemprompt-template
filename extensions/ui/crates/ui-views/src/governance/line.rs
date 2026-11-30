//! The live governance line: one calm row the sidebar foot and the session
//! header both draw. A status dot for the sync state, the instance, the sync
//! words with their age rolling as it grows, and where the policy comes
//! from. The whole line is one polite live region with one label, so a sync
//! that starts, lands or fails is read once. A failure adds the fix it asks
//! for; at Compact the line keeps the dot, the instance and the age.

use systemprompt_harness::client::screen::governance::{Fix, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};
use systemprompt_ui_components::theme::rune_kit::RollingText;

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

fn quiet(t: &Tokens, key: &str, words: String) -> El {
    text(words)
        .key(key.to_owned())
        .font(t.kit.ty.small)
        .color(t.kit.c.text_muted)
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
        .a11y_hidden()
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
    let label = format!(
        "{}: {name}, {}, {}",
        strings::LINE,
        strings::sync_label(line.sync),
        strings::source(line.policy)
    );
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
        .center_y()
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenInstance))
        .child(
            text(name)
                .key("governance-instance-name")
                .font(k.ty.small_medium)
                .color(k.c.text_base)
                .truncate()
                .a11y_hidden(),
        );
    let mut top = row()
        .key("governance-line-top")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            StatusDot::new("governance-dot", tone(line.sync), words.clone())
                .pulse(line.sync.live())
                .build(t)
                .a11y_hidden(),
        )
        .child(instance)
        .child(
            RollingText::new("governance-sync", words)
                .font(k.ty.small)
                .color(ink)
                .spring(t.motion.control)
                .build(k)
                .a11y_hidden(),
        );
    if let Some(remedy) = remedy(line.sync) {
        top = top.child(row().grow(1.0)).child(
            ButtonProps::new("governance-fix", strings::fix(remedy))
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, GovernanceIntent::FixSync(remedy));
                })
                .min_h(touch_height(t, size)),
        );
    }
    // Why: where the policy comes from is the quiet second line, so a
    // narrow sidebar or inspector never truncates the instance to fit it.
    col()
        .key(LIVE_LINE_KEY)
        .role("status")
        .label(label)
        .live_region(LiveRegion::Polite)
        .w_full()
        .motion(t.motion.control)
        .child(top)
        .child(quiet(
            t,
            "governance-policy",
            strings::source(line.policy).to_owned(),
        ))
}
