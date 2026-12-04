//! The Updates section: the version running and its channel, whether a new
//! version downloads by itself, whether its release notes show after it
//! installs, and one button whose words and press follow the update's
//! phase (Check now, Checking, Download update, Downloading n%, Restart to
//! update, Installing, Updates unavailable), as `OpenCode`'s section does.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::SettingsExtras;
use super::account::fact;
use super::layout::card;
use crate::frame::{Dispatch, FrameIntent, UpdateLine, UpdateView, update_strings as words};
use crate::governance::touch_height;
use crate::update::UpdateFlowWords;

/// What the Updates section reads and how its controls reach the host.
///
/// The update as the bar shows it, the two switches' values and their
/// setters, the frame's handler for the button's intent, the rollout group
/// when the host has one, what Support does when the host offers it, and
/// the host's own rows under the button.
pub struct UpdatesAccess<'a, S> {
    pub view: &'a UpdateView,
    pub auto_download: bool,
    pub release_notes: bool,
    pub frame: Dispatch<S>,
    pub set_auto_download: fn(&mut S, bool),
    pub set_release_notes: fn(&mut S, bool),
    pub cohort: Option<String>,
    pub support: Option<fn(&mut S)>,
    pub more: Vec<El>,
}

systemprompt_ui_components::opaque_debug!(UpdatesAccess<'_, S>; S);

// Why: the button's words and the intent it sends; `None` while the phase
// offers nothing to press.
fn action(line: &UpdateLine) -> (String, Option<FrameIntent>) {
    match line {
        UpdateLine::Idle | UpdateLine::UpToDate | UpdateLine::Failed(_) => (
            words::CHECK_NOW.to_owned(),
            Some(FrameIntent::CheckForUpdates),
        ),
        UpdateLine::Checking => (words::ACTION_CHECKING.to_owned(), None),
        UpdateLine::Available { .. } => (
            words::CMD_DOWNLOAD.to_owned(),
            Some(FrameIntent::UpdateDownload),
        ),
        UpdateLine::Downloading { .. } => (
            words::action_downloading(line.percent().unwrap_or_default()),
            None,
        ),
        UpdateLine::Ready { .. } => (words::RESTART.to_owned(), Some(FrameIntent::UpdateRestart)),
        UpdateLine::Installing { .. } => (words::ACTION_INSTALLING.to_owned(), None),
        UpdateLine::Disabled(_) => (words::UNAVAILABLE.to_owned(), None),
    }
}

fn button<S: 'static>(t: &Tokens, access: &UpdatesAccess<'_, S>) -> El {
    let (label, intent) = action(&access.view.line);
    let send = access.frame;
    let kind = if matches!(access.view.line, UpdateLine::Ready { .. }) {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let busy = matches!(
        access.view.line,
        UpdateLine::Checking | UpdateLine::Downloading { .. } | UpdateLine::Installing { .. }
    );
    ButtonProps::new("update-action", label)
        .kind(kind)
        .busy(busy)
        .disabled(intent.is_none() && !busy)
        .view(t, move |st: &mut S| {
            if let Some(intent) = &intent {
                send(st, intent.clone());
            }
        })
}

fn switches<S: 'static>(t: &Tokens, size: SizeClass, access: &UpdatesAccess<'_, S>) -> [El; 2] {
    let auto = access.auto_download;
    let set_auto = access.set_auto_download;
    let notes = access.release_notes;
    let set_notes = access.set_release_notes;
    [
        SwitchProps::new("update-auto-download", words::AUTO_DOWNLOAD, auto)
            .description(words::AUTO_DOWNLOAD_HELP)
            .row(t, size, move |st: &mut S| set_auto(st, !auto)),
        SwitchProps::new("update-release-notes", words::RELEASE_NOTES, notes)
            .description(words::RELEASE_NOTES_HELP)
            .row(t, size, move |st: &mut S| set_notes(st, !notes)),
    ]
}

// Why: the button and Support sit side by side at the leading edge, each as
// wide as its words, so neither stretches across the section. While updates
// are unavailable there is nothing to press: the line above says why, and a
// disabled button would only take the primary place from Support.
fn actions<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    access: &UpdatesAccess<'_, S>,
    l: Locale,
) -> El {
    let support = access.support.map(|open| {
        ButtonProps::new("update-support", UpdateFlowWords::AboutSupport.text(l))
            .kind(ButtonKind::Secondary)
            .view(t, move |st: &mut S| open(st))
            .min_h(touch_height(t, size))
    });
    row()
        .key("update-actions")
        .gap(t.layout.space.sm)
        .center_y()
        .children(
            (!matches!(access.view.line, UpdateLine::Disabled(_)))
                .then(|| button(t, access).min_h(touch_height(t, size))),
        )
        .children(support)
}

pub(super) fn updates<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let s = &t.layout.space;
    let section = col().key("updates").w_full().gap(s.md);
    let Some(access) = &extras.updates else {
        let off = typography::body(t, size, words::NOT_UPDATING).key("updates-off");
        return section.child(card(t, "updates", None, vec![off]));
    };
    let view = access.view;
    let why = match &view.line {
        UpdateLine::Disabled(why) | UpdateLine::Failed(why) => Some(why.clone()),
        _ => view.error.clone(),
    };
    let why = why.map(|cause| {
        typography::meta(t, size, cause)
            .key("updates-why")
            .wrap()
            .w_full()
            .pt(t.layout.space.xs)
            .live_region(LiveRegion::Polite)
    });
    let [auto, notes] = switches(t, size, access);
    let tl = (t, extras.locale);
    let mut rows = vec![
        fact(
            tl,
            "fact-update-version",
            words::SETTINGS_VERSION,
            &view.current,
            size,
        ),
        fact(
            tl,
            "fact-update-channel",
            words::SETTINGS_CHANNEL,
            &view.channel,
            size,
        ),
    ];
    if let Some(cohort) = &access.cohort {
        rows.push(fact(
            tl,
            "fact-update-cohort",
            UpdateFlowWords::AboutCohort.text(extras.locale),
            cohort,
            size,
        ));
    }
    rows.extend([auto, notes]);
    // Why: the update action and why it waits belong to the version they
    // act on, so they close the card rather than float between cards.
    rows.push(
        col()
            .key("updates-footer")
            .w_full()
            .gap(t.layout.space.xs)
            .children(why)
            .child(actions(t, size, access, extras.locale)),
    );
    // Why: the host's own rows (keep running when closed) are settings
    // like the switches above, so they sit in a card of their own rather
    // than loose on the page.
    let more =
        (!access.more.is_empty()).then(|| card(t, "updates-background", None, access.more.clone()));
    section.child(card(t, "updates", None, rows)).children(more)
}
