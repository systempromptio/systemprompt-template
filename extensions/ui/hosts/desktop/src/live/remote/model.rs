//! The Remote control page's model, read from the handle's view and the
//! window's own asks, with the times said in the app's language.

use systemprompt_device_members::remote::ledger::{DeskAudit, DeskAuditEvent};
use systemprompt_device_members::remote::{
    DeskFailure, DeskPhone, DeskStatus, RemoteDeskView, ShownQr,
};
use systemprompt_ui_views::components::locale::{Elapsed, Locale, ago};
use systemprompt_ui_views::remote::{
    LogEntry, LogEvent, PairedPhone, PairingPanel, RelayState, RemoteLoad, RemoteNotOffered,
    RemotePageModel, RemotePlatform, ShownPairingCode,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::RemoteDesk;
use super::effect::PairFailure;

pub(super) fn phone_row(phone: &DeskPhone) -> RowRef {
    RowRef(phone.id.to_string())
}

pub(super) fn seconds_left(shown: &ShownQr, now_ms: i64) -> u32 {
    let expires = i64::try_from(shown.expires_ms).unwrap_or(i64::MAX);
    let left = expires.saturating_sub(now_ms).max(0) / 1000;
    u32::try_from(left).unwrap_or(u32::MAX)
}

fn said(locale: Locale, now_ms: i64, at_ms: i64) -> String {
    let seconds = u64::try_from(now_ms.saturating_sub(at_ms) / 1000).unwrap_or(0);
    ago(locale, Elapsed::from_seconds(seconds))
}

// Why: Insecure is named whether or not the switch is on, since no key
// means no remote control at all; a relay with no signed-in instance is
// not offered.
pub(super) const fn relay_state(view: &RemoteDeskView) -> RelayState {
    match (view.status, view.failure) {
        (DeskStatus::Error, Some(DeskFailure::Insecure)) => RelayState::Insecure,
        _ if !view.enabled => RelayState::Off,
        _ if view.instance.is_none() => RelayState::NotOffered(RemoteNotOffered::SignedOut),
        (DeskStatus::Off, _) => RelayState::Off,
        (DeskStatus::Idle, _) => RelayState::Idle,
        (DeskStatus::Connecting, _) => RelayState::Connecting,
        (DeskStatus::Connected, _) => RelayState::Connected,
        (DeskStatus::Error, Some(DeskFailure::Refused)) => RelayState::Refused,
        (DeskStatus::Error, _) => RelayState::Unreachable,
    }
}

fn panel(desk: &RemoteDesk) -> PairingPanel {
    if desk.creating {
        return PairingPanel::Creating;
    }
    match (&desk.pair_failed, &desk.view.pairing) {
        (Some(PairFailure::Refused), _) => PairingPanel::Refused,
        (Some(PairFailure::Failed(reason)), _) => PairingPanel::Failed {
            reason: reason.to_string(),
        },
        (None, Some(shown)) => match seconds_left(shown, desk.now_ms) {
            0 => PairingPanel::Expired,
            seconds_left => PairingPanel::Shown(ShownPairingCode {
                payload: shown.qr.clone(),
                code: shown.qr.clone(),
                seconds_left,
                copied: desk.copied,
            }),
        },
        (None, None) => PairingPanel::Closed,
    }
}

// Why: the log keeps when each phone last came or went; an online phone
// is seen now and needs no time.
fn last_seen(desk: &RemoteDesk, phone: &DeskPhone, locale: Locale) -> Option<String> {
    if phone.online {
        return None;
    }
    desk.view
        .audit
        .iter()
        .filter(|entry| entry.phone == phone.name)
        .filter(|entry| {
            matches!(
                entry.event,
                DeskAuditEvent::Connected | DeskAuditEvent::Disconnected
            )
        })
        .map(|entry| entry.at)
        .max()
        .map(|at| said(locale, desk.now_ms, at))
}

const fn log_event(event: DeskAuditEvent) -> LogEvent {
    match event {
        DeskAuditEvent::Paired => LogEvent::Paired,
        DeskAuditEvent::Connected => LogEvent::Connected,
        DeskAuditEvent::Disconnected => LogEvent::Disconnected,
        DeskAuditEvent::Revoked => LogEvent::Revoked,
        DeskAuditEvent::Refused => LogEvent::Refused,
    }
}

// Why: the log's times move into the person's own time zone here, so the
// page formats wall-clock times and reads no clock of its own.
pub(super) fn log(audit: &[DeskAudit]) -> Vec<LogEntry> {
    let offset = i64::from(chrono::Local::now().offset().local_minus_utc()) * 1000;
    audit
        .iter()
        .map(|entry| LogEntry {
            phone: entry.phone.clone(),
            event: log_event(entry.event),
            at: entry.at.saturating_add(offset),
            since: entry.since.saturating_add(offset),
            count: entry.count,
        })
        .collect()
}

fn phones(desk: &RemoteDesk, locale: Locale) -> Vec<PairedPhone> {
    desk.view
        .phones
        .iter()
        .map(|phone| PairedPhone {
            id: phone_row(phone),
            name: phone.name.clone(),
            platform: RemotePlatform::Other,
            online: phone.online,
            last_seen: last_seen(desk, phone, locale),
            paired: said(locale, desk.now_ms, phone.paired_at),
        })
        .collect()
}

#[must_use]
pub fn page_model(app: &LiveApp) -> RemotePageModel {
    let desk = &app.remote;
    let locale = app.locale;
    RemotePageModel {
        locale,
        load: if desk.heard {
            RemoteLoad::Ready
        } else {
            RemoteLoad::Loading
        },
        enabled: desk.view.enabled,
        busy: desk.busy,
        asking: desk.asking,
        instance: desk.view.instance.clone().unwrap_or_default(),
        relay: relay_state(&desk.view),
        fingerprint: desk.view.fingerprint.clone(),
        key_changed: desk.key_changed.clone(),
        pairing: panel(desk),
        phones: phones(desk, locale),
        renaming: desk.renaming.clone(),
        rename_empty: desk.rename_empty,
        revoking: desk.revoking.clone(),
        live: desk.shares.clone(),
        log: log(&desk.view.audit),
        log_open: desk.log_open,
    }
}
