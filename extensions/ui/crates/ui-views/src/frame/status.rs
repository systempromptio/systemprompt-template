//! The live governance state: the sync dot (its words in its tooltip and in
//! one polite live region), the Retry a failure offers, and the sidebar
//! foot's icon row (the instance and the sync dot). The toolbar and the
//! sidebar foot draw from here; neither spells the state out in chrome.

use systemprompt_screens::governance::{Fix, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};

use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings, tip};

fn tone(line: SyncLine) -> Tone {
    match line {
        SyncLine::Synced { .. } => Tone::Success,
        SyncLine::Syncing | SyncLine::Waiting => Tone::Info,
        SyncLine::Failed { .. } => Tone::Danger,
        SyncLine::SignedOut | SyncLine::Inactive | SyncLine::NoSync => Tone::Neutral,
    }
}

fn remedy(line: SyncLine) -> Option<Fix> {
    // Why: waiting out a rate limit or an outage is a retry the person can
    // ask for now.
    line.failure().map(|kind| match fix(kind) {
        Fix::Wait => Fix::SyncNow,
        other => other,
    })
}

pub(super) fn retry<S: 'static>(
    t: &Tokens,
    line: SyncLine,
    key_review: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let remedy = remedy(line)?;
    if matches!(remedy, Fix::ReviewKey) && !key_review {
        return None;
    }
    let button = ButtonProps::new("sync-fix", strings::fix(remedy))
        .kind(ButtonKind::Secondary)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::FixSync(remedy))
        });
    Some(sized(button, t, size))
}

// Why: the dot is the line's whole presence in chrome: named with the whole
// state in the tree and in its tooltip, a hit target in size, and a press
// asks the host to show the line in full. A failure's dot is the danger
// tone, so it is seen without words.
pub(super) fn status_button<S: 'static>(
    t: &Tokens,
    line: SyncLine,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let words = strings::sync(line);
    let target = super::hit_target(t, size);
    let el = row()
        .key("sync")
        .role("button")
        .label(words.clone())
        .description(strings::STATUS_OPEN)
        .expanded(open)
        .live_region(LiveRegion::Polite)
        .focusable(true)
        .min_w(target)
        .min_h(target)
        .center()
        .radius(k.radius.sm)
        .on_press(move |state: &mut S| send(state, FrameIntent::ShowStatus))
        .child(
            StatusDot::new("sync-dot", tone(line), words.clone())
                .pulse(line.live())
                .build(t)
                .a11y_hidden(),
        );
    let el = k
        .interactive(el)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus);
    tip(el, &words, &FrameIntent::ShowStatus)
}

// Why: the sidebar foot's actions are icons in one row, each named with its
// keys in its tooltip: the instance, the sync dot and, on a failure, its
// Retry (a word, since an icon alone would not say what it repairs).
pub(super) fn account<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    status: &TitleBarStatus<'_>,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let mut line = row()
        .key("account")
        .role("toolbar")
        .label(strings::ACCOUNT)
        .w_full()
        .gap(s.xxs)
        .center_y();
    if let Some(name) = status.instance {
        let name = strings::instance(name);
        let button = IconButtonProps::new("instance", &glyphs::SHIELD_CHECK, name.clone())
            .kind(IconButtonKind::Ghost)
            .size(control_size(size))
            .view(t, move |state: &mut S| {
                send(state, FrameIntent::OpenInstance)
            });
        line = line.child(tip(
            sized(button, t, size),
            &name,
            &FrameIntent::OpenInstance,
        ));
    }
    let Some(sync) = status.sync else {
        return line;
    };
    line = line.child(status_button(t, sync, status.status_open, size, send));
    line.children(retry(t, sync, status.key_review, size, send))
}
