//! The status flyout the title bar's status control opens: the sync (its
//! line with when it last synced, and the fix a failure offers) and the
//! update (the version running, then by phase: Check now, Download, the
//! download's progress with Cancel, Restart to update with Later and the
//! release notes, the failure with Try again, or why this build does not
//! update itself).

use crate::frame::update_strings::UpdateWords;
use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::indicators::{ProgressBar, Spinner, SpinnerSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::status::fix_button;
use super::status_bar::UpdateBar;
use super::titlebar::control_size;
use super::update::UpdateLine;
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings, update_strings as words};

fn button<S: 'static>(
    t: &Tokens,
    (key, label): (&'static str, &'static str),
    kind: ButtonKind,
    intent: FrameIntent,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    ButtonProps::new(key, label)
        .kind(kind)
        .size(control_size(size))
        .view(t, move |state: &mut S| send(state, intent.clone()))
}

fn heading(t: &Tokens, key: &'static str, copy: &'static str, size: SizeClass) -> El {
    typography::item_title(t, size, copy)
        .key(key)
        .role("heading")
        .level(2)
        .label(copy)
}

fn sync_section<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let line = status.sync.unwrap_or(SyncLine::SignedOut);
    let locale = status.locale;
    col()
        .key("status-sync")
        .role("group")
        .label(UpdateWords::SyncHeading.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .child(heading(
            t,
            "status-sync-heading",
            UpdateWords::SyncHeading.text(locale),
            size,
        ))
        .child(typography::body(t, size, strings::sync(locale, line)).key("status-sync-line"))
        .children(fix_button(
            t,
            line,
            status.key_review,
            (size, send, locale),
            "status-sync-fix",
        ))
}

// Why: the phase's line, and the controls it offers in a row under it.
#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn phase<S: 'static>(
    t: &Tokens,
    bar: &UpdateBar<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> (El, Vec<El>) {
    let b = |key, label, kind, intent| button(t, (key, label), kind, intent, (size, send));
    let body = |copy: String| typography::body(t, size, copy).key("update-line");
    let notes = || {
        bar.view.notes.then(|| {
            b(
                "update-notes",
                UpdateWords::Notes.text(locale),
                ButtonKind::Ghost,
                FrameIntent::ShowReleaseNotes,
            )
        })
    };
    let check = || {
        b(
            "update-check",
            UpdateWords::CheckNow.text(locale),
            ButtonKind::Secondary,
            FrameIntent::CheckForUpdates,
        )
    };
    match &bar.view.line {
        UpdateLine::Idle | UpdateLine::UpToDate => (
            body(UpdateWords::UpToDate.text(locale).to_owned()),
            vec![check()],
        ),
        UpdateLine::Checking => (
            row()
                .key("update-line")
                .role("status")
                .label(UpdateWords::Checking.text(locale))
                .live_region(LiveRegion::Polite)
                .busy(true)
                .gap(t.layout.space.xs)
                .center_y()
                .child(
                    Spinner::new()
                        .size(SpinnerSize::Small)
                        .reduced_motion(bar.reduced_motion)
                        .build(t)
                        .a11y_hidden(),
                )
                .child(typography::body(t, size, UpdateWords::Checking.text(locale)).a11y_hidden()),
            Vec::new(),
        ),
        UpdateLine::Available { version } => {
            let mut controls = vec![b(
                "update-download",
                UpdateWords::Download.text(locale),
                ButtonKind::Primary,
                FrameIntent::UpdateDownload,
            )];
            controls.extend(notes());
            (body(words::available(locale, version)), controls)
        },
        UpdateLine::Downloading {
            version,
            received,
            total,
        } => {
            let percent = bar.view.line.percent().unwrap_or_default();
            let progress = col()
                .key("update-line")
                .w_full()
                .gap(t.layout.space.xxs)
                .child(typography::body(
                    t,
                    size,
                    words::downloading(locale, version),
                ))
                .child(
                    ProgressBar::new("update-progress-bar")
                        .fraction(bar.view.line.fraction().unwrap_or_default())
                        .label(words::percent(locale, percent))
                        .caption()
                        .build(t)
                        .w_full(),
                )
                .child(typography::meta(
                    t,
                    size,
                    strings::pair(
                        locale,
                        &words::percent(locale, percent),
                        &words::bytes(locale, *received, *total),
                    ),
                ));
            let cancel = b(
                "update-cancel",
                UpdateWords::Cancel.text(locale),
                ButtonKind::Secondary,
                FrameIntent::UpdateCancel,
            );
            (progress, vec![cancel])
        },
        UpdateLine::Ready { version } => {
            let mut controls = vec![
                b(
                    "update-restart",
                    UpdateWords::Restart.text(locale),
                    ButtonKind::Primary,
                    FrameIntent::UpdateRestart,
                ),
                b(
                    "update-later",
                    UpdateWords::Later.text(locale),
                    ButtonKind::Secondary,
                    FrameIntent::UpdateLater,
                ),
            ];
            controls.extend(notes());
            (body(words::ready(locale, version)), controls)
        },
        UpdateLine::Installing { version } => {
            let busy = ButtonProps::new("update-restart", UpdateWords::Restart.text(locale))
                .kind(ButtonKind::Primary)
                .size(control_size(size))
                .busy(true)
                .view(t, move |state: &mut S| {
                    send(state, FrameIntent::UpdateRestart);
                });
            (body(words::installing(locale, version)), vec![busy])
        },
        UpdateLine::Failed(message) => {
            let again = b(
                "update-check",
                UpdateWords::TryAgain.text(locale),
                ButtonKind::Secondary,
                FrameIntent::CheckForUpdates,
            );
            (body(message.clone()), vec![again])
        },
        UpdateLine::Disabled(why) => (body(why.clone()), Vec::new()),
    }
}

fn update_section<S: 'static>(
    t: &Tokens,
    bar: &UpdateBar<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> El {
    let s = &t.layout.space;
    let (line, controls) = phase(t, bar, (size, send), locale);
    let error = bar.view.error.as_ref().map(|cause| {
        typography::meta(t, size, cause.clone())
            .key("update-error")
            .role("alert")
            .live_region(LiveRegion::Polite)
    });
    let controls = (!controls.is_empty()).then(|| {
        row()
            .key("update-controls")
            .gap(s.xs)
            .center_y()
            .children(controls)
    });
    col()
        .key("status-update")
        .role("group")
        .label(UpdateWords::UpdateHeading.text(locale))
        .w_full()
        .gap(s.xs)
        .child(heading(
            t,
            "status-update-heading",
            UpdateWords::UpdateHeading.text(locale),
            size,
        ))
        .child(
            typography::meta(t, size, words::current(locale, &bar.view.current))
                .key("update-current"),
        )
        .child(line)
        .children(error)
        .children(controls)
}

pub(super) fn body<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    bar: &UpdateBar<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    col()
        .key("status-flyout-body")
        .w_full()
        .gap(t.layout.space.md)
        .child(sync_section(t, status, size, send))
        .child(update_section(t, bar, (size, send), status.locale))
}
