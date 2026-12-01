//! The command palette: the kit's palette over the window, listing the
//! frame's commands as the bar offers them (the two side toggles among
//! them), one entry per destination (one the instance refuses listed with
//! its reason, taking no choice), the working pane's Back, Forward and Close
//! while it holds a subject, the sessions in the list, each Settings
//! section, the model and project pickers, the colour scheme, signing out
//! and quitting. A choice runs the same handler its own control does.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::components::palette::{
    CommandPalette, PaletteEntry, PaletteEvents, PaletteState,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, MenuItem, Shortcut, Tx};
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{
    Destination, FrameIntent, FrameOffers, destination_entries, frame_commands, palette_entries,
};
use systemprompt_ui_views::pickers::{PickerKind, session_items};
use systemprompt_ui_views::settings::{SettingsSection, ThemeChoice};

use super::intents::{self, MODEL_CHIP};
use super::work::strings as work_strings;
use super::{Effect, LiveApp, work};

pub const PALETTE_KEY: &str = "palette";
const PALETTE: &str = "Command palette";
const DESTINATION: &str = "OpenDestination:";
const SESSION: &str = "Session:";
const SECTION: &str = "Settings:";
const PICK_MODEL: &str = "PickModel";
const LIGHT: &str = "Theme:light";
const DARK: &str = "Theme:dark";
const SIGN_OUT: &str = "SignOut";
const QUIT: &str = "Quit";
const PANE_BACK: &str = "Work:Back";
const PANE_FORWARD: &str = "Work:Forward";
const PANE_CLOSE: &str = "Work:Close";

const GROUP_GENERAL: &str = "General";
const GROUP_SETTINGS: &str = "Settings";
const GROUP_VIEW: &str = "View";

const SECTIONS: [(SettingsSection, &str); 9] = [
    (SettingsSection::Account, "Settings: Account"),
    (SettingsSection::Models, "Settings: Models"),
    (SettingsSection::Agents, "Settings: Agents and skills"),
    (SettingsSection::Servers, "Settings: MCP servers"),
    (SettingsSection::Permissions, "Settings: Permissions"),
    (SettingsSection::Appearance, "Settings: Appearance"),
    (SettingsSection::Shortcuts, "Settings: Shortcuts"),
    (SettingsSection::Updates, "Settings: Updates"),
    (SettingsSection::About, "Settings: About"),
];

fn state(s: &mut LiveApp) -> &mut PaletteState {
    &mut s.palette
}

// Why: every entry the palette lists, in the order it groups them: the
// frame's own commands, the destinations, the sessions, then the host's.
#[must_use]
pub fn entries(app: &LiveApp, offers: FrameOffers, listed: &[Destination]) -> Vec<PaletteEntry> {
    let mut all = palette_entries(offers);
    all.extend(destination_entries(listed));
    if !app.work.pane.is_empty() {
        all.push(PaletteEntry::new(
            PANE_BACK,
            work_strings::PANE_BACK,
            GROUP_VIEW,
        ));
        all.push(PaletteEntry::new(
            PANE_FORWARD,
            work_strings::PANE_FORWARD,
            GROUP_VIEW,
        ));
        all.push(PaletteEntry::new(
            PANE_CLOSE,
            work_strings::PANE_CLOSE,
            GROUP_VIEW,
        ));
    }
    all.extend(
        session_items(&app.sidebar_rows())
            .into_iter()
            .map(|item| PaletteEntry::new(format!("{SESSION}{}", item.id), item.label, item.group)),
    );
    let signed_in = !app.needs_sign_in();
    all.extend(update_entries(app));
    if signed_in {
        all.push(PaletteEntry::new(PICK_MODEL, "Choose model", GROUP_GENERAL));
        all.extend(SECTIONS.iter().map(|(section, label)| {
            PaletteEntry::new(format!("{SECTION}{}", section.id()), *label, GROUP_SETTINGS)
        }));
    }
    all.push(PaletteEntry::new(LIGHT, "Use the light scheme", GROUP_VIEW));
    all.push(PaletteEntry::new(DARK, "Use the dark scheme", GROUP_VIEW));
    if signed_in {
        all.push(PaletteEntry::new(SIGN_OUT, "Sign out", GROUP_GENERAL));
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
        .map(|c| PaletteEntry::new(c.id, c.label, c.group))
}

fn update_command(id: &str) -> Option<FrameIntent> {
    [FrameIntent::UpdateRestart, FrameIntent::UpdateDownload]
        .into_iter()
        .find(|intent| intent.command_id() == id)
}

fn frame_command(id: &str) -> Option<FrameIntent> {
    Some(match id {
        "NewSession" => FrameIntent::NewSession,
        "ToggleSidebar" => FrameIntent::Work(WorkIntent::ToggleSidebar),
        "OpenProjectSwitcher" => FrameIntent::OpenProjectSwitcher,
        "OpenInstance" => FrameIntent::OpenInstance,
        "FixSync" => FrameIntent::FixSync(Fix::SyncNow),
        "ClearSearch" => FrameIntent::ClearSearch,
        "ShowStatus" => FrameIntent::ShowStatus,
        "ToggleInspector" => FrameIntent::Work(WorkIntent::TogglePane),
        "RetrySessions" => FrameIntent::RetrySessions,
        "OpenHome" => FrameIntent::OpenHome,
        "NextTab" => FrameIntent::NextTab,
        "PreviousTab" => FrameIntent::PreviousTab,
        "GoBack" => FrameIntent::GoBack,
        "GoForward" => FrameIntent::GoForward,
        "PrevSession" => FrameIntent::PrevSession,
        "NextSession" => FrameIntent::NextSession,
        "PrevUnseen" => FrameIntent::PrevUnseen,
        "NextUnseen" => FrameIntent::NextUnseen,
        "SearchSessions" => FrameIntent::SearchSessions,
        "ReopenClosedTab" => FrameIntent::ReopenClosedTab,
        "ToggleFullscreen" => FrameIntent::ToggleFullscreen,
        "About" => FrameIntent::About,
        "ExportLogs" => FrameIntent::ExportLogs,
        "Quit" => FrameIntent::Quit,
        "ZoomIn" => FrameIntent::ZoomIn,
        "ZoomOut" => FrameIntent::ZoomOut,
        "ZoomReset" => FrameIntent::ZoomReset,
        "CheckForUpdates" => FrameIntent::CheckForUpdates,
        "ShowReleaseNotes" => FrameIntent::ShowReleaseNotes,
        _ => return None,
    })
}

// Why: the macOS menu bar lists the palette's frame commands under their
// groups, each with its key as the menu's equivalent, so a Mac finds them
// where Mac apps keep them; a command that acts on a row is left out.
#[must_use]
pub fn menu_items() -> Vec<MenuItem<LiveApp>> {
    frame_commands()
        .iter()
        .filter_map(|command| {
            let intent = menu_command(command.id)?;
            let item =
                MenuItem::with_action(command.label, move |app: &mut LiveApp, _: &mut Tx| {
                    intents::frame(app, intent.clone());
                })
                .id(format!("menu-{}", command.id))
                .menu(command.group);
            Some(
                match command
                    .keybind
                    .and_then(|spec| spec.parse::<Shortcut>().ok())
                {
                    Some(keys) => item.key_equivalent(keys),
                    None => item,
                },
            )
        })
        .collect()
}

fn menu_command(id: &str) -> Option<FrameIntent> {
    if id == FrameIntent::OpenPalette.command_id() {
        return Some(FrameIntent::OpenPalette);
    }
    frame_command(id)
}

fn section(id: &str) -> Option<SettingsSection> {
    SECTIONS.iter().map(|(s, _)| *s).find(|s| s.id() == id)
}

// Why: the chosen entry, run as its own control would run it; the palette
// is closed first so a layer the entry opens is the one on top.
pub fn run(app: &mut LiveApp, id: &str) {
    app.palette.close();
    if let Some(destination) = id.strip_prefix(DESTINATION) {
        intents::frame(app, FrameIntent::OpenDestination(destination.to_owned()));
    } else if let Some(session) = id.strip_prefix(SESSION) {
        if let Ok(session) = SessionId::parse(session) {
            intents::frame(app, FrameIntent::SelectSession(session));
        }
    } else if let Some(chosen) = id.strip_prefix(SECTION).and_then(section) {
        app.open_settings(Some(chosen));
    } else if let Some(intent) = frame_command(id).or_else(|| update_command(id)) {
        intents::frame(app, intent);
    } else {
        match id {
            PICK_MODEL => app.picker.open(PickerKind::Model, MODEL_CHIP),
            LIGHT => app.set_theme(ThemeChoice::Light),
            DARK => app.set_theme(ThemeChoice::Dark),
            SIGN_OUT => intents::frame(app, FrameIntent::SignOut),
            QUIT => app.push(Effect::Quit),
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
    let _trigger =
        CommandPalette::new(PALETTE_KEY, PALETTE, entries).build(t, &app.palette, events, layer);
}
