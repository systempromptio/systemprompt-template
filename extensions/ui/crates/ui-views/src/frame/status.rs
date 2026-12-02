//! The live governance state: the sync dot (its words in its tooltip and in
//! one polite live region) and the Retry a failure offers, both drawn once,
//! in the header row's status control, and the account row at the sidebar's
//! foot and on Home: the instance's control with its name beside it.

use crate::frame::strings::FrameWords;
use systemprompt_screens::governance::{Fix, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings, tip};

const fn tone(line: SyncLine) -> Tone {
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
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> Option<El> {
    fix_button(t, line, key_review, (size, send, locale), "sync-fix")
}

// Why: the failure's fix under its own key, so the bar's Retry and the
// status flyout's are told apart.
pub(super) fn fix_button<S: 'static>(
    t: &Tokens,
    line: SyncLine,
    key_review: bool,
    (size, send, locale): (SizeClass, Dispatch<S>, Locale),
    key: &'static str,
) -> Option<El> {
    let remedy = remedy(line)?;
    if matches!(remedy, Fix::ReviewKey) && !key_review {
        return None;
    }
    let button = ButtonProps::new(key, strings::fix(locale, remedy))
        .kind(ButtonKind::Secondary)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::FixSync(remedy));
        });
    Some(sized(button, t, size))
}

// Why: the dot is named with the whole state in the tree and in its
// tooltip, a hit target in size, and a press asks the host to show the line
// in full. A failure's dot is the danger tone, so it is seen without words.
// It holds still while syncing: the open session's run dot is the window's
// one loop (section 4), and the state is in the tone and the words.
pub(super) fn status_button<S: 'static>(
    t: &Tokens,
    line: SyncLine,
    open: bool,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let words = strings::sync(locale, line);
    let target = super::hit_target(t, size);
    let el = row()
        .key("sync")
        .role("button")
        .label(words.clone())
        .description(FrameWords::StatusOpen.text(locale))
        .expanded(open)
        .live_region(LiveRegion::Polite)
        .focusable(true)
        .min_w(target)
        .min_h(target)
        .center()
        .radius(t.layout.control_radius)
        .on_press(move |state: &mut S| send(state, FrameIntent::ShowStatus))
        .child(
            StatusDot::new("sync-dot", tone(line), words.clone())
                .build(t)
                .a11y_hidden(),
        );
    let el = k
        .interactive(el)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus);
    tip(el, &words, &FrameIntent::ShowStatus)
}

// Why: the account row: the instance as an icon named with its keys in its
// tooltip. The sync state is the header's status control alone.
pub(crate) fn account<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    status: &TitleBarStatus<'_>,
    send: Dispatch<S>,
) -> El {
    let locale = status.locale;
    let instance = status.instance.map(|name| {
        let name = strings::instance(locale, name);
        let button = IconButtonProps::new("instance", &glyphs::SHIELD_CHECK, name.clone())
            .kind(IconButtonKind::Ghost)
            .size(control_size(size))
            .view(t, move |state: &mut S| {
                send(state, FrameIntent::OpenInstance);
            });
        tip(sized(button, t, size), &name, &FrameIntent::OpenInstance)
    });
    account_row(t, size, status, instance)
}

// Why: the account row around the control that leads it: the instance's
// own button, or the account menu's trigger where the host wires the menu,
// with the instance's name in words beside it, so the row says whose
// window this is and never reads as a lone icon.
pub(super) fn account_row(
    t: &Tokens,
    size: SizeClass,
    status: &TitleBarStatus<'_>,
    instance: Option<El>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let locale = status.locale;
    let name = status.instance.map(|name| {
        text(strings::instance(locale, name))
            .key("account-name")
            .font(TextRole::Body.style(t, size))
            .color(k.c.text_muted)
            .shrink()
            .min_w(s.none)
            .truncate()
            .a11y_hidden()
    });
    row()
        .key("account")
        .role("toolbar")
        .label(FrameWords::Account.text(locale))
        .w_full()
        .gap(s.xxs)
        .center_y()
        .children(instance)
        .children(name)
}
