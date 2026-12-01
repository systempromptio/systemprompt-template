//! The command palette: the kit's palette over the window, listing the
//! frame's commands as the bar offers them, one entry per admitted
//! destination, the sessions in the list, each Settings section, the model
//! and project pickers, the colour scheme, signing out and quitting. A
//! choice runs the same handler its own control does.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::components::palette::{
    CommandPalette, PaletteEntry, PaletteEvents, PaletteState,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{
    Destination, FrameIntent, FrameOffers, destination_entries, palette_entries,
};
use systemprompt_ui_views::pickers::{PickerKind, session_items};
use systemprompt_ui_views::settings::{SettingsSection, ThemeChoice};

use super::intents::{self, MODEL_CHIP};
use super::{Effect, LiveApp};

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

const GROUP_GENERAL: &str = "General";
const GROUP_SETTINGS: &str = "Settings";
const GROUP_VIEW: &str = "View";

const SECTIONS: [(SettingsSection, &str); 6] = [
    (SettingsSection::Account, "Settings: Account"),
    (SettingsSection::Models, "Settings: Models"),
    (SettingsSection::Permissions, "Settings: Permissions"),
    (SettingsSection::Appearance, "Settings: Appearance"),
    (SettingsSection::Shortcuts, "Settings: Shortcuts"),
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
    all.extend(
        session_items(&app.sidebar_rows())
            .into_iter()
            .map(|item| PaletteEntry::new(format!("{SESSION}{}", item.id), item.label, item.group)),
    );
    let signed_in = !app.needs_sign_in();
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
    all.push(PaletteEntry::new(QUIT, "Quit", GROUP_GENERAL));
    all
}

fn frame_command(id: &str) -> Option<FrameIntent> {
    Some(match id {
        "NewSession" => FrameIntent::NewSession,
        "ToggleSidebar" => FrameIntent::ToggleSidebar,
        "OpenProjectSwitcher" => FrameIntent::OpenProjectSwitcher,
        "OpenInstance" => FrameIntent::OpenInstance,
        "FixSync" => FrameIntent::FixSync(Fix::SyncNow),
        "ClearSearch" => FrameIntent::ClearSearch,
        "ShowStatus" => FrameIntent::ShowStatus,
        "RetrySessions" => FrameIntent::RetrySessions,
        "OpenHome" => FrameIntent::OpenHome,
        "NextTab" => FrameIntent::NextTab,
        "PreviousTab" => FrameIntent::PreviousTab,
        _ => return None,
    })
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
    } else if let Some(intent) = frame_command(id) {
        intents::frame(app, intent);
    } else {
        match id {
            PICK_MODEL => app.picker.open(PickerKind::Model, MODEL_CHIP),
            LIGHT => app.set_theme(ThemeChoice::Light),
            DARK => app.set_theme(ThemeChoice::Dark),
            SIGN_OUT => app.sign_out(),
            QUIT => app.push(Effect::Quit),
            other => {
                tracing::info!(entry = other, "a palette entry this window does not list was chosen");
            },
        }
    }
}

// Why: the kit builds a trigger with its overlay; the title bar draws the
// palette's own button, so only the overlay is drawn, and only while open.
pub fn layer(app: &LiveApp, t: &Tokens, entries: &[PaletteEntry], layer: &mut Vec<El>) {
    if !app.palette.is_open() {
        return;
    }
    let events = PaletteEvents {
        access: state,
        intent: Box::new(run),
    };
    // Why: discard-ok: the trigger is the title bar's own palette button.
    let _trigger =
        CommandPalette::new(PALETTE_KEY, PALETTE, entries).build(t, &app.palette, events, layer);
}
