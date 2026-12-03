//! What the phone needs from the device, implemented by each host:
//!
//! a store for what the shell keeps between launches (the last instance
//! address and the preferences; never a credential, which the mobile core
//! keeps in its own vault), the push token, a camera scan for a pairing
//! code, opening an address, and haptics.
//!
//! A request that answers later (a push token, a scanned code, a browser
//! redirect) comes back through the matching [`crate::PhoneState`] call.
//!
//! Dictation, the notification permission, the system's notification
//! settings, the file picker, the clipboard and the web pane for a rendered
//! document page have default bodies that do nothing (or answer that the
//! host has none), so a host that offers none of them implements only the
//! rest; what the device answers comes back
//! through [`crate::PhoneState::dictation`],
//! [`crate::PhoneState::push_permission`],
//! [`crate::PhoneState::file_picked`] and, for a file the device would not
//! hand over ([`PickRefusal`]), [`crate::PhoneState::file_refused`].
//!
//! [`MemoryPlatform`] keeps everything in memory and records each effect,
//! for tests and pictures.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

pub use systemprompt_mobile_app::phone::{DictationReport, DictationStop, PushPermission};

/// The feel of a moment, played by the host's feedback generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HapticKind {
    Commit,
    Deny,
    Snap,
    Refused,
    // Why: a choice moved (a picker's row, a segment).
    Select,
    // Why: a light tap for something small that went through (text copied).
    Light,
    // Why: a firmer tap for a press that takes hold (a row lifted, a sheet
    // let go past its half).
    Medium,
}

// Why: the largest file a pick hands over, the instance's default upload
// ceiling; a host checks the size before it reads the bytes.
pub const LARGEST_PICK: usize = 64 * 1024 * 1024;

/// Why the device's picker did not hand over the file that was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PickRefusal {
    // Why: larger than [`LARGEST_PICK`]; its bytes were never read.
    TooLarge,
    Unread,
}

/// The device services the phone shell calls.
pub trait DevicePlatform: Send + Sync {
    fn read_kept(&self, key: &str) -> Option<String>;
    fn write_kept(&self, key: &str, value: &str) -> bool;
    fn request_push_token(&self);
    fn request_pairing_scan(&self);
    fn open_url(&self, url: &str);
    fn haptic(&self, kind: HapticKind);
    fn start_dictation(&self) {}
    fn stop_dictation(&self) {}
    fn request_push_permission(&self) {}
    fn open_notification_settings(&self) {}
    // Why: opens the device's file picker. True when one opened; what was
    // picked (or nothing) comes back through
    // [`crate::PhoneState::file_picked`], a file the device would not hand
    // over through [`crate::PhoneState::file_refused`].
    fn pick_file(&self) -> bool {
        false
    }
    // Why: writes text to the clipboard. False when the host has none.
    fn copy_text(&self, _text: &str) -> bool {
        false
    }
    // Why: whether the host lays a web pane over the Drive's page slot
    // (`systemprompt_ui_views::drive::section::DRIVE_PAGE_FRAME_KEY`) to
    // show the page [`crate::PhoneState::page_pane`] names.
    fn shows_pages(&self) -> bool {
        false
    }
}

/// One thing the shell asked of the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Kept(String),
    PushTokenRequested,
    PairingScanRequested,
    OpenedUrl(String),
    Haptic(HapticKind),
    DictationStarted,
    DictationStopped,
    PushPermissionRequested,
    NotificationSettingsOpened,
    FilePickRequested,
    TextCopied(String),
}

/// A device in memory that records what it was asked.
#[derive(Debug, Default)]
pub struct MemoryPlatform {
    kept: Mutex<BTreeMap<String, String>>,
    effects: Mutex<Vec<Effect>>,
    // Why: off, the memory device has no file picker, clipboard or web
    // pane, as a host shell that has not implemented them.
    files: bool,
}

impl MemoryPlatform {
    // Why: a device with a file picker, a clipboard and a web pane.
    #[must_use]
    pub fn with_files() -> Self {
        Self {
            files: true,
            ..Self::default()
        }
    }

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
    fn read_kept(&self, key: &str) -> Option<String> {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned()
    }

    fn write_kept(&self, key: &str, value: &str) -> bool {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), value.to_owned());
        self.record(Effect::Kept(key.to_owned()));
        true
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

    fn pick_file(&self) -> bool {
        if self.files {
            self.record(Effect::FilePickRequested);
        }
        self.files
    }

    fn copy_text(&self, text: &str) -> bool {
        if self.files {
            self.record(Effect::TextCopied(text.to_owned()));
        }
        self.files
    }

    fn shows_pages(&self) -> bool {
        self.files
    }
}
