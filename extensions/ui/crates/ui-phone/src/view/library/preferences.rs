//! Settings on the phone: the shared grouped pages, drawn from the Settings
//! section's state.
//!
//! The list of pages is the Settings destination; each page is pushed on
//! the phone's own stack, so it slides in, comes back with the edge swipe
//! and the system Back, and its title sits in the phone's header. A sheet
//! (the instances, signing out) rises from the bottom over the frame.

use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::rune::{El, col, el};
use systemprompt_ui_sections::settings::{SettingsIntent, SettingsSection};
use systemprompt_ui_views::settings::grouped::{
    GroupedHost, settings_page, settings_root, settings_sheet,
};

use super::super::Ctx;
use super::super::states::scroll_page;
use crate::state::PhoneState;

pub const SHEET_KEY: &str = "settings-sheet-panel";

const HOST: GroupedHost<PhoneState> = GroupedHost {
    send: PhoneState::settings_intent,
    address: |s| &mut s.settings.page.address,
};

pub(crate) fn preferences(c: &Ctx<'_>, s: &PhoneState) -> El {
    let list = settings_root(c.t, &s.settings.page, HOST);
    scroll_page(c, s, "preferences", "Settings", vec![list])
}

pub(crate) fn setting(c: &Ctx<'_>, s: &PhoneState, section: SettingsSection) -> El {
    let groups = settings_page(c.t, &s.settings.page, section, HOST);
    scroll_page(c, s, "setting", section.title_in(s.locale), vec![groups])
}

fn close(s: &mut PhoneState) {
    s.settings_intent(SettingsIntent::CloseSheet);
}

// Why: the sheet floats over the frame as a card clear of the home
// indicator and the keyboard; a press on the scrim closes it.
pub(crate) fn sheet(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let Some(content) = settings_sheet(c.t, &s.settings.page, HOST) else {
        return Vec::new();
    };
    let t = c.t;
    let sp = &t.layout.space;
    let panel = col()
        .key(SHEET_KEY)
        .w_full()
        .py(sp.lg)
        .px(sp.sm)
        .radius(t.layout.surface_radius)
        .fill(t.phone.canvas)
        .child(content)
        .modal(true, close);
    let scrim = el()
        .key("settings-sheet-scrim")
        .absolute(sp.none, sp.none)
        .w_full()
        .h_full()
        .fill(t.phone.scrim)
        .a11y_hidden();
    let holder = col()
        .key("settings-sheet-layer")
        .absolute(sp.none, sp.none)
        .w_full()
        .h_full()
        .px(sp.sm)
        .pb(c.insets.lift() + sp.sm)
        .child(el().key("settings-sheet-space").grow(1.0))
        .child(motion::still(panel));
    vec![motion::overlay(t, scrim), motion::dialog(t, holder)]
}
