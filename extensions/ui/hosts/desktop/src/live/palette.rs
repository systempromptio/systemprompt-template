//! The command palette: the kit's palette over the window,
//!
//! listing the frame's commands as the bar offers them (the two side toggles
//! among them), one entry per destination (one the instance refuses listed with
//! its reason, taking no choice), the working pane's Back, Forward and Close
//! while it holds a subject, the sessions in the list, each Settings section,
//! the model and project pickers, the colour scheme, signing out and quitting,
//! and, while Messages is admitted, one entry per conversation (opening its
//! thread) and one per person or agent in the directory (starting a direct
//! message), and, while a session, a document or an approval is in front,
//! one "Share to" entry per conversation this account posts to, and the
//! open document's own commands (its workspace's, its workbook's or deck's)
//! while it is in front.
//!
//! A choice runs the same handler its own control does.

use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::palette::{
    CommandPalette, PaletteEntry, PaletteEvents, PaletteState,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{
    Destination, FrameIntent, FrameOffers, destination_entries_in, frame_commands,
    palette_entries_in,
};
use systemprompt_ui_views::pickers::{PickerKind, session_items};
use systemprompt_ui_views::settings::{SettingsSection, ThemeChoice};

use super::intents::{self, MODEL_CHIP};
use super::palette_messages::{self, messages_entries};
use super::toasts::words::HostWords;
use super::{Effect, LiveApp, work};

pub const PALETTE_KEY: &str = "palette";
const DESTINATION: &str = "OpenDestination:";
const SESSION: &str = "Session:";
const SECTION: &str = "Settings:";
const PICK_MODEL: &str = "PickModel";
const LIGHT: &str = "Theme:light";
const DARK: &str = "Theme:dark";
const SIGN_OUT: &str = "SignOut";
const PANE_BACK: &str = "Work:Back";
const PANE_FORWARD: &str = "Work:Forward";
const PANE_CLOSE: &str = "Work:Close";

const SECTIONS: [SettingsSection; 9] = [
    SettingsSection::Account,
    SettingsSection::Models,
    SettingsSection::Agents,
    SettingsSection::Servers,
    SettingsSection::Permissions,
    SettingsSection::Appearance,
    SettingsSection::Shortcuts,
    SettingsSection::Updates,
    SettingsSection::About,
];

const fn state(s: &mut LiveApp) -> &mut PaletteState {
    &mut s.palette
}

// Why: every entry the palette lists, in the order it groups them: the
// frame's own commands, the destinations, the sessions, then the host's,
// each in the language chosen in Settings.
#[must_use]
pub fn entries(app: &LiveApp, offers: FrameOffers, listed: &[Destination]) -> Vec<PaletteEntry> {
    let locale = app.locale;
    let say = |word: HostWords| word.text(locale);
    let mut all = palette_entries_in(offers, locale);
    all.extend(destination_entries_in(listed, locale));
    if !app.work.pane.is_empty() {
        for (id, word) in [
            (PANE_BACK, HostWords::PaneBack),
            (PANE_FORWARD, HostWords::PaneForward),
            (PANE_CLOSE, HostWords::PaneClose),
        ] {
            all.push(PaletteEntry::new(id, say(word), say(HostWords::GroupView)));
        }
    }
    all.extend(
        session_items(&app.sidebar_rows())
            .into_iter()
            .map(|item| PaletteEntry::new(format!("{SESSION}{}", item.id), item.label, item.group)),
    );
    let signed_in = !app.needs_sign_in();
    if signed_in {
        all.extend(messages_entries(app));
        all.extend(super::destinations::brain::palette_entries(app));
        all.extend(super::drive::ui::palette_entries(app));
    }
    all.extend(update_entries(app));
    let general = say(HostWords::GroupGeneral);
    if signed_in {
        all.push(PaletteEntry::new(
            PICK_MODEL,
            say(HostWords::ChooseModel),
            general,
        ));
        all.extend(SECTIONS.iter().map(|section| {
            let label =
                HostWords::SettingsSection.say(locale, &[("section", section.title_in(locale))]);
            PaletteEntry::new(
                format!("{SECTION}{}", section.id()),
                label,
                say(HostWords::GroupSettings),
            )
        }));
    }
    all.push(PaletteEntry::new(
        LIGHT,
        say(HostWords::LightScheme),
        say(HostWords::GroupView),
    ));
    all.push(PaletteEntry::new(
        DARK,
        say(HostWords::DarkScheme),
        say(HostWords::GroupView),
    ));
    if signed_in {
        all.push(PaletteEntry::new(
            SIGN_OUT,
            say(HostWords::SignOut),
            general,
        ));
    }
    all
}

// Why: the update's steps the frame table leaves to the host, listed while
// the update's phase allows them.
fn update_entries(app: &LiveApp) -> Option<PaletteEntry> {
    let intent = if app.update.phase.can_restart() {
        FrameIntent::UpdateRestart
    } else if app.update.phase.can_install() {
        FrameIntent::UpdateDownload
    } else {
        return None;
    };
    frame_commands()
        .iter()
        .find(|c| c.id == intent.command_id())
        .map(|c| PaletteEntry::new(c.id, c.label_in(app.locale), c.group_in(app.locale)))
}

fn section(id: &str) -> Option<SettingsSection> {
    SECTIONS.into_iter().find(|s| s.id() == id)
}

// Why: the chosen entry, run as its own control would run it; the palette
// is closed first so a layer the entry opens is the one on top.
pub fn run(app: &mut LiveApp, id: &str) {
    app.palette.close();
    let moves = id.starts_with(SECTION) || super::remote::opens(id);
    if moves && !super::knowledge::may_leave(app, super::knowledge::Leave::Palette(id.to_owned())) {
        return;
    }
    if super::shell_extras::run_palette(app, id)
        || super::remote::run_palette(app, id)
        || palette_messages::run(app, id)
        || super::destinations::brain::run_palette(app, id)
        || super::drive::ui::run_palette(app, id)
    {
        return;
    }
    if let Some(destination) = id.strip_prefix(DESTINATION) {
        intents::frame(app, FrameIntent::OpenDestination(destination.to_owned()));
    } else if let Some(session) = id.strip_prefix(SESSION) {
        if let Ok(session) = SessionId::parse(session) {
            intents::frame(app, FrameIntent::SelectSession(session));
        }
    } else if let Some(chosen) = id.strip_prefix(SECTION).and_then(section) {
        app.open_settings(Some(chosen));
    } else if let Some(intent) = FrameIntent::from_command_id(id) {
        intents::frame(app, intent);
    } else {
        match id {
            PICK_MODEL => app.picker.open(PickerKind::Model, MODEL_CHIP),
            LIGHT => app.set_theme(ThemeChoice::Light),
            DARK => app.set_theme(ThemeChoice::Dark),
            PANE_BACK => work::work(app, WorkIntent::Back),
            PANE_FORWARD => work::work(app, WorkIntent::Forward),
            PANE_CLOSE => work::work(app, WorkIntent::Close),
            other => {
                tracing::info!(
                    entry = other,
                    "a palette entry this window does not list was chosen"
                );
            },
        }
    }
}

// Why: a palette dismissed without a choice hands focus back to the
// composer, where it was before the chord (N8).
pub fn dismissed(app: &mut LiveApp) {
    app.push(Effect::FocusInput);
}

// Why: the kit builds a trigger with its overlay; the title bar draws the
// palette's own button, so only the overlay is drawn, and only while open.
pub fn layer(app: &LiveApp, t: &Tokens, entries: &[PaletteEntry], layer: &mut Vec<El>) {
    if !app.palette.is_open() {
        return;
    }
    let events = PaletteEvents::new(state, Box::new(run)).on_close(dismissed);
    // Why: discard-ok: the trigger is the title bar's own palette button.
    let _trigger = CommandPalette::new(PALETTE_KEY, HostWords::Palette.text(app.locale), entries)
        .locale(app.locale)
        .build(t, &app.palette, events, layer);
}
