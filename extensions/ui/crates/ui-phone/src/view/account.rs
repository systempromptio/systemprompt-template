//! The account line at the foot of the navigation: who is signed in, to
//! which instance, the live sync state as a small mark, and the way into
//! Settings. A press on the line opens the account's own page.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, Haptic, Tx, col, row};
use systemprompt_ui_views::settings::SettingsSection;

use super::Ctx;
use super::nav::{glyph, label};
use super::words::ShellWords as W;
use crate::model::Connection;
use crate::route::{Destination, Screen};
use crate::state::PhoneState;

const fn sync(connection: &Connection) -> (W, Status) {
    match connection {
        Connection::Online => (W::Synced, Status::Success),
        Connection::Reconnecting { .. } => (W::Reconnecting, Status::Warning),
        Connection::Offline => (W::Offline, Status::Danger),
        Connection::Stale { .. } => (W::NotSynced, Status::Warning),
    }
}

fn settings(c: &Ctx<'_>, s: &PhoneState) -> El {
    let destination = Destination::Preferences;
    let button = IconButtonProps::new(
        destination.key(),
        glyph(destination),
        label(destination, s.locale),
    )
    .kind(IconButtonKind::Ghost)
    .size(super::control(c.size))
    .pressed(*s.routes.root() == Screen::Preferences)
    .view(c.t, move |s: &mut PhoneState| s.go(destination));
    super::touch(button, c)
}

pub(super) fn account(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sp = &c.t.layout.space;
    let name = s
        .user
        .clone()
        .unwrap_or_else(|| W::SignedIn.text(s.locale).to_owned());
    let (sync_words, tone) = sync(&s.connection);
    let sync_words = sync_words.text(s.locale);
    let words = s.instance.as_ref().map_or_else(
        || format!("{name} · {sync_words}"),
        |instance| format!("{name} · {instance} · {sync_words}"),
    );
    let mut item = GroupedRow::new("account", name.clone())
        .leading(Avatar::new(name.clone(), name).build(c.t))
        .label(words)
        .trailing(grouped::mark(
            c.t,
            "sync",
            sync_words,
            tone.colors(c.t).solid,
            false,
        ));
    if let Some(instance) = &s.instance {
        item = item.subtitle(instance.clone());
    }
    let mut line = row().key("account-line").w_full().center_y().pr(sp.xs);
    if !s.admitted.preferences {
        return line.child(col().grow(1.0).min_w(sp.none).child(item.build(c.t)));
    }
    let item = item
        .selected(*s.routes.top() == Screen::Setting(SettingsSection::Account))
        .on_press_tx(|s: &mut PhoneState, tx: &mut Tx| {
            tx.haptic(Haptic::Selection);
            s.open_account();
        });
    line = line.child(
        col()
            .key("account-box")
            .grow(1.0)
            .min_w(sp.none)
            .child(item.build(c.t)),
    );
    line.child(settings(c, s))
}
