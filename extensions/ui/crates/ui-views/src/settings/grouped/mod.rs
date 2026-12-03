//! Settings as grouped pages, drawn from the section's state alone.
//!
//! A list of the pages (each row its glyph, name, current value and a
//! chevron), and each page as groups of rows under quiet headers with a
//! footnote where one helps. A choice is a checked row, a switch is a
//! switch, a destructive action stands apart, and what the host cannot
//! serve says why in its place. The host pushes a page its own way and lays
//! a sheet over its frame; nothing here knows which host that is.

mod account;
mod catalogue;
mod device;
mod look;
mod parts;
mod root;
mod sheet;
mod words;

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_sections::settings::{SettingsIntent, SettingsSection, SettingsState};

pub use root::summary;
pub use sheet::{SettingsSheet, settings_sheet};

pub const NOTICE_KEY: &str = "settings-notice";

/// How a grouped page hands an intent to the host's state.
pub type Send<S> = fn(&mut S, SettingsIntent);

/// The host's intent handler and its lens onto the address being typed.
#[derive(Debug)]
pub struct GroupedHost<S> {
    pub send: Send<S>,
    pub address: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for GroupedHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for GroupedHost<S> {}

// Why: a request that did not go through is said at the top of the page it
// was made on, with its reason, until the person acts again.
fn notice(t: &Tokens, state: &SettingsState) -> Option<El> {
    let notice = state.notice?;
    Some(
        Callout::new(
            NOTICE_KEY,
            CalloutTone::Warning,
            notice.title.words().text(state.locale),
            state.problem_text(notice.problem),
        )
        .size_class(SizeClass::Compact)
        .build(t),
    )
}

fn page(t: &Tokens, state: &SettingsState, key: String, groups: Vec<El>) -> El {
    col()
        .key(key)
        .w_full()
        .gap(t.layout.space.lg)
        .children(notice(t, state))
        .children(groups)
}

pub fn settings_root<S: 'static>(t: &Tokens, state: &SettingsState, host: GroupedHost<S>) -> El {
    page(
        t,
        state,
        "settings-root".to_owned(),
        root::groups(t, state, host.send),
    )
}

pub fn settings_page<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    section: SettingsSection,
    host: GroupedHost<S>,
) -> El {
    let send = host.send;
    let groups = match section {
        SettingsSection::Account => account::account(t, state, send),
        SettingsSection::Models => catalogue::models(t, state, send),
        SettingsSection::Agents => catalogue::agents(t, state, send),
        SettingsSection::Servers => catalogue::servers(t, state, send),
        SettingsSection::Permissions => catalogue::policy(t, state, send),
        SettingsSection::Appearance => look::appearance(t, state, send),
        SettingsSection::Notifications => device::notifications(t, state, send),
        SettingsSection::Updates => device::updates(t, state, send),
        SettingsSection::About => device::about(t, state, send),
        SettingsSection::Shortcuts => Vec::new(),
    };
    page(t, state, format!("settings-page-{}", section.id()), groups)
}
