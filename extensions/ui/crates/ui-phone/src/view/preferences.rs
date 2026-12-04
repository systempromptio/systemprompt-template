//! Settings on the phone: the shared grouped pages, drawn from the Settings
//! section's state.
//!
//! The list of pages is the Settings destination; each page is pushed on
//! the phone's own stack, so it slides in, comes back with the edge swipe
//! and the system Back, and its title sits in the phone's header. A sheet
//! (the instances, signing out) is the overlay layer's bottom sheet.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::settings::{SettingsIntent, SettingsSection};
use systemprompt_ui_views::settings::grouped::{
    GroupedHost, settings_page, settings_root, settings_sheet,
};

use super::Ctx;
use super::overlay::Sheet;
use super::states::scroll_page;
use super::words::ShellWords as W;
use crate::state::PhoneState;

const SHEET: &str = "settings";
pub const SHEET_KEY: &str = "settings-sheet";

const HOST: GroupedHost<PhoneState> = GroupedHost {
    send: PhoneState::settings_intent,
    address: |s| &mut s.settings.page.address,
};

pub(crate) fn preferences(c: &Ctx<'_>, s: &PhoneState) -> El {
    let list = settings_root(c.t, &s.settings.page, HOST);
    scroll_page(c, s, "preferences", W::Settings.text(c.locale), vec![list])
}

pub(crate) fn setting(c: &Ctx<'_>, s: &PhoneState, section: SettingsSection) -> El {
    let groups = settings_page(c.t, &s.settings.page, section, HOST);
    scroll_page(c, s, "setting", section.title_in(s.locale), vec![groups])
}

fn close(s: &mut PhoneState) {
    s.settings_intent(SettingsIntent::CloseSheet);
}

// Why: opened by the frame, once, since at Compact the page under the top
// one is drawn too and would open the same sheet again.
pub(crate) fn open_settings_sheet(c: &Ctx<'_>, s: &PhoneState) {
    let Some(content) = settings_sheet(c.t, &s.settings.page, HOST) else {
        return;
    };
    let sheet = content
        .body
        .into_iter()
        .fold(Sheet::new(SHEET, content.title, close), Sheet::child);
    c.overlay.sheet(c, s, sheet);
}
