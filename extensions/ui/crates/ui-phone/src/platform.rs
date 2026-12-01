//! What the phone needs from the device, implemented by each host: secure
//! storage (the Keychain on iOS, the Keystore on Android), the push token, a
//! camera scan for a pairing code, opening an address, and haptics. A request
//! that answers later (a push token, a scanned code, a browser redirect) comes
//! back through the matching [`crate::PhoneState`] call.
//!
//! Dictation, the notification permission and the system's notification
//! settings have default bodies that do nothing, so a host that offers none
//! of them implements only the rest; what the device answers comes back
//! through [`crate::PhoneState::dictation`] and
//! [`crate::PhoneState::push_permission`].
//!
//! [`MemoryPlatform`] keeps everything in memory and records each effect,
//! for tests and pictures.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// The feel of a moment, played by the host's feedback generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HapticKind {
    Commit,
    Deny,
    Snap,
    Refused,
}

/// Why dictation stopped without words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DictationStop {
    NothingHeard,
    NotAvailable,
    NoPermission,
}

/// What the device's recogniser reports: the words so far, the words it
/// settled on, or why it stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictationReport {
    Listening { heard: String },
    Heard { words: String },
    Stopped { reason: DictationStop },
}

/// Whether the app may post notifications, as the device last said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PushPermission {
    Granted,
    NotAsked,
    Denied,
}

/// The device services the phone shell calls.
pub trait DevicePlatform: Send + Sync {
    fn read_secret(&self, key: &str) -> Option<String>;
    fn write_secret(&self, key: &str, value: &str) -> bool;
    fn delete_secret(&self, key: &str);
    fn request_push_token(&self);
    fn request_pairing_scan(&self);
    fn open_url(&self, url: &str);
    fn haptic(&self, kind: HapticKind);
    fn start_dictation(&self) {}
    fn stop_dictation(&self) {}
    fn request_push_permission(&self) {}
    fn open_notification_settings(&self) {}
}

/// One thing the shell asked of the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    SecretWritten(String),
    SecretDeleted(String),
    PushTokenRequested,
    PairingScanRequested,
    OpenedUrl(String),
    Haptic(HapticKind),
    DictationStarted,
    DictationStopped,
    PushPermissionRequested,
    NotificationSettingsOpened,
}

/// A device in memory that records what it was asked.
#[derive(Debug, Default)]
pub struct MemoryPlatform {
    secrets: Mutex<BTreeMap<String, String>>,
    effects: Mutex<Vec<Effect>>,
}

impl MemoryPlatform {
    fn record(&self, effect: Effect) {
        self.effects
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(effect);
    }

    #[must_use]
    pub fn effects(&self) -> Vec<Effect> {
        self.effects
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    #[must_use]
    pub fn opened(&self) -> Vec<String> {
        self.effects()
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::OpenedUrl(url) => Some(url),
                _ => None,
            })
            .collect()
    }

    #[must_use]
    pub fn haptics(&self) -> Vec<HapticKind> {
        self.effects()
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::Haptic(kind) => Some(kind),
                _ => None,
            })
            .collect()
    }
}

impl DevicePlatform for MemoryPlatform {
    fn read_secret(&self, key: &str) -> Option<String> {
        self.secrets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned()
    }

    fn write_secret(&self, key: &str, value: &str) -> bool {
        self.secrets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), value.to_owned());
        self.record(Effect::SecretWritten(key.to_owned()));
        true
    }

    fn delete_secret(&self, key: &str) {
        self.secrets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(key);
        self.record(Effect::SecretDeleted(key.to_owned()));
    }

    fn request_push_token(&self) {
        self.record(Effect::PushTokenRequested);
    }

    fn request_pairing_scan(&self) {
        self.record(Effect::PairingScanRequested);
    }

    fn open_url(&self, url: &str) {
        self.record(Effect::OpenedUrl(url.to_owned()));
    }

    fn haptic(&self, kind: HapticKind) {
        self.record(Effect::Haptic(kind));
    }

    fn start_dictation(&self) {
        self.record(Effect::DictationStarted);
    }

    fn stop_dictation(&self) {
        self.record(Effect::DictationStopped);
    }

    fn request_push_permission(&self) {
        self.record(Effect::PushPermissionRequested);
    }

    fn open_notification_settings(&self) {
        self.record(Effect::NotificationSettingsOpened);
    }
}
