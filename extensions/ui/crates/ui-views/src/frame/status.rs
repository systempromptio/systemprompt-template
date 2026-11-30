//! The live governance line: the sync state as a status dot with its rolling
//! words in one polite live region, the instance chip, the Retry a failure
//! offers, and the compact banner that states a failure's cause. The title
//! bar and the sidebar's account line draw from here.

use systemprompt_harness::client::screen::governance::{Fix, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::motion::pressable;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};
use systemprompt_ui_components::theme::rune_kit::RollingText;
use systemprompt_ui_components::typography::TextRole;

use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings};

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
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let remedy = remedy(line)?;
    let button = ButtonProps::new("sync-fix", strings::fix(remedy))
        .kind(ButtonKind::Secondary)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::FixSync(remedy))
        });
    Some(sized(button, t, size))
}

// Why: one polite live region for the line, so a sync that starts, lands
// or fails is read once; the dot and the words change colour on the control
// token and the words roll rather than swap. On a compact width the dot
// stands alone and the banner carries the words.
pub(super) fn sync(t: &Tokens, line: SyncLine, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let words = strings::sync(line);
    let mut sync = row()
        .key("sync")
        .role("status")
        .label(words.clone())
        .live_region(LiveRegion::Polite)
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .motion(t.motion.control)
        .child(
            StatusDot::new("sync-dot", tone(line), words)
                .pulse(line.live())
                .build(t)
                .a11y_hidden(),
        );
    if size.is_compact() {
        return sync;
    }
    let ink = if line.failure().is_some() {
        Tone::Danger.colors(t).fg
    } else {
        k.c.text_muted
    };
    sync = sync.child(
        RollingText::new("sync-line", strings::sync_short(line))
            .font(TextRole::Meta.style(t, size))
            .color(ink)
            .spring(t.motion.control)
            .build(k)
            .a11y_hidden(),
    );
    if let Some(cause) = strings::sync_cause(line) {
        sync = sync.child(
            text(cause)
                .key("sync-cause")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    }
    sync
}

// Why: on a compact width the bar has room for the dot alone, so the dot is
// the line's target: named with the whole state in the tree, a touch target
// in size, and a press asks the host to open the line as a sheet.
pub(super) fn status_button<S: 'static>(
    t: &Tokens,
    line: SyncLine,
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
        .live_region(LiveRegion::Polite)
        .focusable(true)
        .min_w(target)
        .min_h(target)
        .center()
        .motion(t.motion.control)
        .on_press(move |state: &mut S| send(state, FrameIntent::ShowStatus))
        .child(
            StatusDot::new("sync-dot", tone(line), words)
                .pulse(line.live())
                .build(t)
                .a11y_hidden(),
        );
    pressable(
        t,
        k.interactive(el)
            .focus_ring(s.xxs, s.none, k.c.border_focus),
    )
}

// Why: the sidebar foot's governance line: the instance chip over the live
// sync line and, on a failure, its Retry. The sidebar is narrow, so the
// chip and the line stack.
pub(super) fn account<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    status: &TitleBarStatus<'_>,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let mut top = row().key("account-top").w_full().gap(s.xs).center_y();
    if let Some(name) = status.instance {
        top = top.child(chip(t, size, &strings::instance(name), send));
    }
    top = top.child(col().grow(1.0));
    if let Some(button) = retry(t, status.sync, SizeClass::Regular, send) {
        top = top.child(button);
    }
    col()
        .key("account")
        .role("group")
        .label(strings::ACCOUNT)
        .w_full()
        .gap(s.xxs)
        .child(top)
        .child(sync(t, status.sync, SizeClass::Regular))
}

// Why: the instance is a chip: a pill on the control fill with a hairline,
// pressable to open the instance's details.
fn chip<S: 'static>(t: &Tokens, size: SizeClass, name: &str, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let chip = row()
        .key("instance-name")
        .role("button")
        .label(name.to_owned())
        .description(strings::INSTANCE)
        .min_h(TextRole::Meta.style(t, size).line_height + s.xs)
        .px(s.sm)
        .center_y()
        .radius(t.layout.radius_full)
        .fill(k.c.layer_02)
        .border(t.layout.hairline, k.c.border_muted)
        .child(
            text(name.to_owned())
                .key("instance-label")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .truncate()
                .a11y_hidden(),
        );
    let chip = k
        .interactive(chip.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenInstance));
    pressable(t, chip)
}

// Why: on a compact width the bar has room for the dot alone, so a failure's
// cause and its action take a line of their own under it.
pub(super) fn banner<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    status: &TitleBarStatus<'_>,
    send: Dispatch<S>,
) -> Option<El> {
    let k = &t.kit;
    let s = &t.layout.space;
    let cause = strings::sync_cause(status.sync)?;
    let tone = Tone::Danger.colors(t);
    let mut line = row()
        .key("sync-banner")
        .role("alert")
        .label(format!("{}: {cause}", strings::SYNC_ISSUE))
        .live_region(LiveRegion::Polite)
        .w_full()
        .px(s.sm)
        .py(s.xxs)
        .gap(s.sm)
        .center_y()
        .fill(tone.bg)
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            k.c.border_muted,
        )
        .child(
            text(cause)
                .key("sync-banner-cause")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    if let Some(button) = retry(t, status.sync, SizeClass::Compact, send) {
        line = line.child(button);
    }
    Some(line)
}
