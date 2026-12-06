//! The sidebar foot's status as the window reads it.
//!
//! The one pill chosen from the active account (a lapse, an instance out of
//! reach, a session ending soon) and the updater (staged, installing,
//! downloading), the build's release track, and the status simulator dev and
//! canary builds step through from the palette. A quiet window draws no pill:
//! the account row names the instance and the header carries the sync.

use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_ui_views::accounts::InstanceStatus;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent};
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::frame::channel::{
    Preview, PreviewStep, ReleaseTrack, preview_command, preview_next, preview_simulated,
    preview_words, status_preview,
};
use systemprompt_ui_views::frame::status_pill::{
    Pill, PillInputs, PillKind, UpdateItem, status_pill,
};
use systemprompt_ui_views::frame::work::Shown;
use systemprompt_ui_views::frame::{AccountTrouble, FootStatus, FrameIntent, UpdateLine};

use super::toasts::words::HostWords;
use super::{LiveApp, intents, work};

pub const PREVIEW_ID: &str = "StatusPreview";

#[must_use]
pub fn track(app: &LiveApp) -> ReleaseTrack {
    ReleaseTrack::from_key(app.update.policy.channel)
}

fn trouble(app: &LiveApp) -> Option<AccountTrouble> {
    if super::accounts::lapse_model(app).is_some() {
        return Some(AccountTrouble::SignIn);
    }
    let pill = super::accounts::pill_model(app);
    match pill.current.map(|c| c.status) {
        Some(InstanceStatus::Lapsed(_) | InstanceStatus::PersonExpired) => {
            Some(AccountTrouble::SignIn)
        },
        Some(InstanceStatus::Unreachable | InstanceStatus::TooOld { .. }) => {
            Some(AccountTrouble::Unreachable)
        },
        _ => pill.ending_soon.then_some(AccountTrouble::Expiring),
    }
}

// Why: the pill as the host's own state chooses it, the simulator aside.
#[must_use]
pub fn real_pill(app: &LiveApp) -> Option<Pill> {
    let locale = app.locale;
    let view = app.update_view();
    let label: String;
    let update = match &view.line {
        UpdateLine::Ready { .. } => Some(UpdateItem::Staged {
            busy: false,
            runnable: app.update.phase.can_restart(),
        }),
        UpdateLine::Installing { .. } => Some(UpdateItem::Staged {
            busy: true,
            runnable: false,
        }),
        UpdateLine::Downloading { version, .. } => {
            label = format!("{version} · {}%", view.line.percent().unwrap_or(0));
            Some(UpdateItem::Downloading { label: &label })
        },
        _ => None,
    };
    let inputs = PillInputs {
        account: trouble(app).map(|t| (t.tone(), t.words(locale))),
        update,
        signed_in: false,
        healthy: false,
    };
    status_pill(&inputs, locale)
}

#[must_use]
pub fn pill(app: &LiveApp) -> Option<Pill> {
    if let Some(step) = app.status_preview
        && let Preview::Step(shown) = status_preview(track(app), step, app.locale)
    {
        return shown;
    }
    real_pill(app)
}

// Why: a simulated pill only says so; a real one opens the accounts page
// or installs the staged update, as its own control would.
pub fn press(app: &mut LiveApp) {
    if app.status_preview.is_some() {
        let words = preview_simulated(app.locale).to_owned();
        toast(app, words);
        return;
    }
    match real_pill(app).map(|p| p.kind) {
        Some(PillKind::Account) => super::accounts::open(app),
        Some(PillKind::Install) => intents::frame(app, FrameIntent::UpdateRestart),
        _ => {},
    }
}

#[must_use]
pub fn parts(app: &LiveApp, t: &Tokens, window: f32) -> FootStatus<LiveApp> {
    let width = match work::view::fitted(app, window).sidebar {
        Shown::Docked(w) | Shown::Overlay(w) => w,
        Shown::Hidden | Shown::Closed => t.layout.sidebar_width,
    };
    FootStatus {
        pill: pill(app),
        track: track(app),
        width,
        press: Some(press),
    }
}

fn toast(app: &mut LiveApp, title: String) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    app.toast_at(ToastSpec::new(Tone::Neutral, title), None, now);
}

// Why: listed on every build, so a release build answers why it has no
// simulator rather than the command vanishing.
#[must_use]
pub fn palette_entry(app: &LiveApp) -> PaletteEntry {
    let locale = app.locale;
    PaletteEntry::new(
        PREVIEW_ID,
        preview_command(locale),
        HostWords::GroupGeneral.text(locale),
    )
}

pub fn run_palette(app: &mut LiveApp, id: &str) -> bool {
    if id != PREVIEW_ID {
        return false;
    }
    let locale = app.locale;
    let words = match preview_next(track(app), app.status_preview, locale) {
        PreviewStep::Withheld(why) => why.to_owned(),
        PreviewStep::Show(step) => {
            app.status_preview = Some(step);
            preview_words(Some(step), locale)
        },
        PreviewStep::Done => {
            app.status_preview = None;
            preview_words(None, locale)
        },
    };
    toast(app, words);
    true
}

// Why: Escape ends a running status preview from anywhere in the window and
// says so, as stepping past its last state does.
pub fn escape(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    if ev.key != Key::Escape || app.status_preview.is_none() {
        return false;
    }
    app.status_preview = None;
    let words = preview_words(None, app.locale);
    toast(app, words);
    true
}
