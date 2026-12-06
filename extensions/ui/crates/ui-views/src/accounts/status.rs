//! How an instance's status reads: its dot's tone, its sentence, the few
//! words the pill shows and the one action its row offers first.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::AccountsWords as W;
use super::{AccountsIntent, InstanceRow, InstanceStatus, LapseCause, Synced};

pub(super) const fn tone(status: &InstanceStatus) -> Tone {
    match status {
        InstanceStatus::SignedIn => Tone::Success,
        InstanceStatus::Lapsed(_) | InstanceStatus::PersonExpired => Tone::Warning,
        InstanceStatus::Unreachable | InstanceStatus::TooOld { .. } => Tone::Danger,
        InstanceStatus::Checking | InstanceStatus::SignedOut => Tone::Neutral,
    }
}

pub(super) const fn lapse(cause: LapseCause) -> W {
    match cause {
        LapseCause::Expired => W::LapseExpired,
        LapseCause::Revoked => W::LapseRevoked,
        LapseCause::Refused => W::LapseRefused,
        LapseCause::SessionEnded => W::LapseSessionEnded,
    }
}

pub(super) fn too_old(l: Locale, version: &str, needs: &str) -> String {
    W::StatusTooOld.say(l, &[("version", version), ("needs", needs)])
}

// Why: the sentence under an instance's name, which is also the status
// dot's name for a reader.
pub(super) fn line(l: Locale, row: &InstanceRow) -> String {
    let status = status_line(l, row);
    match &row.synced {
        None => status,
        Some(synced) => W::LineSynced.say(
            l,
            &[("status", &status), ("synced", &synced_line(l, synced))],
        ),
    }
}

#[must_use]
pub fn synced_line(l: Locale, synced: &Synced) -> String {
    match synced {
        Synced::JustNow => W::SyncedJustNow.text(l).to_owned(),
        Synced::Minutes(n) => W::SyncedMinutes.say(l, &[("count", &n.to_string())]),
        Synced::Hours(n) => W::SyncedHours.say(l, &[("count", &n.to_string())]),
        Synced::At(time) => W::SyncedAt.say(l, &[("time", time)]),
    }
}

fn status_line(l: Locale, row: &InstanceRow) -> String {
    match &row.status {
        InstanceStatus::Checking => W::StatusChecking.text(l).to_owned(),
        InstanceStatus::SignedIn => row.user.as_deref().map_or_else(
            || W::StatusSignedIn.text(l).to_owned(),
            |user| W::StatusSignedInAs.say(l, &[("user", user)]),
        ),
        InstanceStatus::Lapsed(cause) => lapse(*cause).text(l).to_owned(),
        InstanceStatus::PersonExpired => W::StatusPersonExpired.text(l).to_owned(),
        InstanceStatus::Unreachable => W::StatusUnreachable.text(l).to_owned(),
        InstanceStatus::TooOld { version, needs } => too_old(l, version, needs),
        InstanceStatus::SignedOut => W::StatusSignedOut.text(l).to_owned(),
    }
}

pub(super) const fn short(status: &InstanceStatus, ending_soon: bool) -> W {
    match status {
        InstanceStatus::SignedIn if ending_soon => W::PillExpiring,
        InstanceStatus::SignedIn => W::PillConnected,
        InstanceStatus::Checking => W::PillChecking,
        InstanceStatus::Lapsed(_) | InstanceStatus::PersonExpired => W::PillSignIn,
        InstanceStatus::Unreachable => W::PillUnreachable,
        InstanceStatus::TooOld { .. } => W::PillTooOld,
        InstanceStatus::SignedOut => W::PillSignedOut,
    }
}

// Why: the one action a row shows as a button; the rest are in its menu.
// A version too old has none here: the instance has to be updated.
pub(super) fn primary(row: &InstanceRow) -> Option<(W, AccountsIntent)> {
    let id = row.id.clone();
    match row.status {
        InstanceStatus::SignedIn if !row.active => {
            Some((W::MakeActive, AccountsIntent::Activate(id)))
        },
        InstanceStatus::Lapsed(_) | InstanceStatus::PersonExpired => {
            Some((W::SignInAgain, AccountsIntent::SignInAgain(id)))
        },
        InstanceStatus::SignedOut => Some((W::SignIn, AccountsIntent::SignInAgain(id))),
        InstanceStatus::Unreachable => Some((W::Recheck, AccountsIntent::Recheck(id))),
        InstanceStatus::SignedIn | InstanceStatus::Checking | InstanceStatus::TooOld { .. } => None,
    }
}
