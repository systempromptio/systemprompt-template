//! How Settings moves: an intent from a view, an answer from the host.
//! Nothing here reads a clock, a store or the network; every effect is a
//! request handed to the port.

mod answers;
mod choices;

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::intent::SettingsIntent;
use super::model::SettingsSection;
use super::port::{SettingsPort, SettingsRequest};
use super::problem::SettingsProblem;
use super::state::{SettingsState, Sheet};
use super::words::SettingsSay;
use crate::row::RowRef;

pub use answers::answer;

fn read<P: SettingsPort>(port: &mut P, section: SettingsSection) {
    if !port.settings().device.offers(section) || section == SettingsSection::Shortcuts {
        return;
    }
    port.settings().reading(section);
    port.request(SettingsRequest::Read(section));
}

// Why: Settings came on screen: it speaks the app's language and every
// page's facts are read again, so the list's values are never older than
// the visit.
pub fn enter<P: SettingsPort>(port: &mut P, locale: Locale) {
    port.settings().locale = locale;
    for section in port.settings().sections() {
        read(port, section);
    }
}

fn open<P: SettingsPort>(port: &mut P, section: SettingsSection) {
    let s = port.settings();
    if !s.device.offers(section) {
        return;
    }
    s.open = Some(section);
    s.copied = false;
    port.request(SettingsRequest::Show(Some(section)));
    read(port, section);
}

// Why: Back closes what is on top: the sheet, then the page, then Settings.
fn back<P: SettingsPort>(port: &mut P) {
    let s = port.settings();
    if s.sheet.is_some() {
        close_sheet(s);
    } else if s.open.take().is_some() {
        port.request(SettingsRequest::Show(None));
    } else {
        port.request(SettingsRequest::Leave);
    }
}

fn close_sheet(s: &mut SettingsState) {
    s.sheet = None;
    s.busy = false;
    s.sheet_problem = None;
    s.switching = None;
}

fn show(s: &mut SettingsState, sheet: Sheet) {
    close_sheet(s);
    s.sheet = Some(sheet);
}

fn submit_instance<P: SettingsPort>(port: &mut P) {
    let s = port.settings();
    let address = s.address.text.trim().to_owned();
    if address.is_empty() {
        s.sheet_problem = Some(SettingsProblem::Address);
        return;
    }
    s.sheet_problem = None;
    s.busy = true;
    port.request(SettingsRequest::Discover(address));
}

fn switch_to<P: SettingsPort>(port: &mut P, at: RowRef) {
    let s = port.settings();
    if s.instances.iter().any(|row| row.id == at && row.active) {
        close_sheet(s);
        return;
    }
    s.sheet_problem = None;
    s.busy = true;
    s.switching = Some(at.clone());
    port.request(SettingsRequest::Switch(at));
}

fn sign_out<P: SettingsPort>(port: &mut P) {
    let s = port.settings();
    if s.busy {
        return;
    }
    s.sheet_problem = None;
    s.busy = true;
    port.request(SettingsRequest::SignOut);
}

// Why: what a support request needs, in the page's language: the build and
// the instance, never a credential.
fn diagnostics(s: &SettingsState) -> String {
    let about = s.about.ready().cloned().unwrap_or_default();
    let instance = s
        .account
        .ready()
        .map_or_else(String::new, |account| account.address.clone());
    SettingsSay::Diagnostics.say(
        s.locale,
        &[
            ("version", &about.version),
            ("build", &about.build),
            ("core", &about.core),
            ("instance", &instance),
        ],
    )
}

// Why: one intent carried out: the section moves, and what it asks goes to
// the host. A notice left by the last request is gone once the person acts.
pub fn dispatch<P: SettingsPort>(port: &mut P, intent: SettingsIntent) {
    port.settings().notice = None;
    match intent {
        SettingsIntent::Open(section) => open(port, section),
        SettingsIntent::Back => back(port),
        SettingsIntent::Retry => {
            if let Some(section) = port.settings().open {
                read(port, section);
            } else {
                let locale = port.settings().locale;
                enter(port, locale);
            }
        },
        SettingsIntent::Set(change) => choices::set(port, change),
        SettingsIntent::ShowInstances => {
            show(port.settings(), Sheet::Instances);
            port.request(SettingsRequest::Instances);
        },
        SettingsIntent::AddInstance => {
            let s = port.settings();
            show(s, Sheet::AddInstance);
            s.address.clear();
        },
        SettingsIntent::SubmitInstance => submit_instance(port),
        SettingsIntent::SwitchTo(at) => switch_to(port, at),
        SettingsIntent::AskSignOut => show(port.settings(), Sheet::SignOut),
        SettingsIntent::ConfirmSignOut => sign_out(port),
        SettingsIntent::CloseSheet => close_sheet(port.settings()),
        SettingsIntent::AllowPush => port.request(SettingsRequest::AllowPush),
        SettingsIntent::OpenNotificationSettings => {
            port.request(SettingsRequest::NotificationSettings);
        },
        SettingsIntent::CopyDiagnostics => {
            let text = diagnostics(port.settings());
            port.settings().copied = false;
            port.request(SettingsRequest::Copy(text));
        },
        SettingsIntent::OpenLicences => port.request(SettingsRequest::Licences),
        SettingsIntent::OpenStore => port.request(SettingsRequest::Store),
    }
}
