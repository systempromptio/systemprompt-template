//! Remote control drawn into the window: its page in a scroll area in the
//! centre, the live line beside the title bar's header, and its entries in
//! the command palette.

use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::components::scroll::ScrollArea;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, row};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::remote::{
    RemoteHost, RemoteIntent, remote_bindings_in, remote_live, remote_page,
};
use systemprompt_ui_views::transcript::{Reach, RowRef};

use super::super::LiveApp;
use super::super::runner::settle;
use super::super::toasts::words::HostWords;
use super::model::{page_model, phone_row};
use super::words::RemoteHostWords;
use super::{intent, is_open, open};

const OPEN: &str = "Remote:open";
const BOUND: &str = "Remote:";

fn send(app: &mut LiveApp, pressed: RemoteIntent) {
    intent(app, pressed);
    settle(app);
}

const fn name_field(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.remote.name
}

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let host = RemoteHost {
        send,
        name: &app.remote.name,
        edit: name_field,
    };
    let drawn = remote_page(t, &page_model(app), host, size, layer);
    ScrollArea::new("remote-scroll")
        .label(RemoteHostWords::Scroll.text(app.locale))
        .child(drawn)
        .build(t)
}

// Why: while a phone drives a session its line sits beside the header, as
// `DynWork`'s title bar indicator does.
#[must_use]
pub fn with_live(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    head: Option<El>,
) -> Option<El> {
    let Some(live) = remote_live(t, &page_model(app), send, size) else {
        return head;
    };
    Some(match head {
        Some(head) => row()
            .items_center()
            .gap(t.layout.space.sm)
            .child(head)
            .child(live),
        None => live,
    })
}

// Why: a phone's entry acts on the phone whose name is edited, else the
// first listed; a share's on the first session a phone drives.
fn targeted(app: &LiveApp, intent: RemoteIntent) -> Option<RemoteIntent> {
    let share = || app.remote.shares.first().map(|s| s.session.clone());
    match intent {
        RemoteIntent::OpenShared(_) => share().map(RemoteIntent::OpenShared),
        RemoteIntent::StopSharing(_) => share().map(RemoteIntent::StopSharing),
        other => Some(other),
    }
}

fn focused(app: &LiveApp) -> Option<RowRef> {
    app.remote
        .renaming
        .clone()
        .or_else(|| app.remote.view.phones.first().map(phone_row))
}

fn bound(app: &LiveApp, at: usize) -> Option<RemoteIntent> {
    let bindings = remote_bindings_in(app.locale);
    let intent = bindings.get(at)?.intent(focused(app))?;
    targeted(app, intent)
}

#[must_use]
pub fn palette_entries(app: &LiveApp) -> Vec<PaletteEntry> {
    let locale = app.locale;
    let group = HostWords::GroupSettings.text(locale);
    let title = RemoteHostWords::Title.text(locale);
    let mut all = vec![PaletteEntry::new(
        OPEN,
        HostWords::SettingsSection.say(locale, &[("section", title)]),
        group,
    )];
    if !is_open(app) {
        return all;
    }
    for (at, binding) in remote_bindings_in(locale).iter().enumerate() {
        if let Reach::Palette(label) = binding.reach
            && bound(app, at).is_some()
        {
            all.push(PaletteEntry::new(format!("{BOUND}{at}"), label, title));
        }
    }
    all
}

// Why: a chosen remote entry, run as its control runs it; false when the
// entry is not remote control's.
// Why: the palette entry that moves the window to Remote, which the
// Knowledge guard asks about first.
pub fn opens(id: &str) -> bool {
    id == OPEN
}

pub fn run_palette(app: &mut LiveApp, id: &str) -> bool {
    if id == OPEN {
        open(app);
        return true;
    }
    let Some(at) = id.strip_prefix(BOUND).and_then(|at| at.parse().ok()) else {
        return false;
    };
    if let Some(chosen) = bound(app, at) {
        intent(app, chosen);
    }
    true
}
