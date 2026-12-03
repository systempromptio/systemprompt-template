//! The Account page: who is signed in, the instance and how its copy
//! stands, the way to another instance, and signing out, which stands
//! apart and asks first.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::settings::{AccountFacts, SettingsIntent, SettingsState, SyncState};

use super::Send;
use super::parts::{Group, action, fact, held, press};
use super::words::PageWords;

const fn sync(state: SyncState) -> PageWords {
    match state {
        SyncState::Synced => PageWords::Synced,
        SyncState::Syncing => PageWords::Syncing,
        SyncState::Waiting => PageWords::SyncWaiting,
        SyncState::Offline => PageWords::SyncOffline,
        SyncState::SignedOut => PageWords::SyncSignedOut,
    }
}

fn groups<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    account: &AccountFacts,
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let w = |word: PageWords| word.text(l);
    let device = state.device.name(l);
    let mut who = Vec::new();
    if let Some(user) = &account.user {
        who.push(fact(t, l, "user", w(PageWords::SignedInAs), user));
    }
    if let Some(organisation) = &account.organisation {
        who.push(fact(
            t,
            l,
            "organisation",
            w(PageWords::Organisation),
            organisation,
        ));
    }
    let instance = vec![
        fact(t, l, "instance", w(PageWords::Name), &account.instance),
        fact(t, l, "address", w(PageWords::Address), &account.address),
        fact(t, l, "sync", w(PageWords::Sync), w(sync(account.sync))),
    ];
    let switch = action(
        t,
        "switch-instance",
        w(PageWords::SwitchInstance),
        t.kit.c.text_accent,
        press(send, SettingsIntent::ShowInstances),
    );
    let out = action(
        t,
        "sign-out",
        w(PageWords::SignOut),
        t.kit.c.danger.fg,
        press(send, SettingsIntent::AskSignOut),
    );
    let mut groups = Vec::new();
    if !who.is_empty() {
        groups.push(Group::new("who", who).draw(t));
    }
    groups.push(
        Group::new("instance", instance)
            .header(w(PageWords::GroupInstance))
            .draw(t),
    );
    groups.push(Group::new("switch", vec![switch]).draw(t));
    groups.push(
        Group::new("sign-out", vec![out])
            .note(PageWords::SignOutNote.say(l, &[("device", device)]))
            .draw(t),
    );
    groups
}

pub(super) fn account<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    held(t, state, &state.account, send, |account| {
        groups(t, state, account, send)
    })
}
