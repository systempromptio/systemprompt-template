//! The phone app on iOS: `sp_ui_phone_create` mounts the phone shell
//! (`systemprompt-ui-phone`) with a live client over the shared mobile core,
//! in place of the gate spike's view.
//!
//! The device side is [`IosDevice`]: addresses the shell asks to open go out
//! through `sp_ui_take_urls` with Rune's own URL requests, the push token,
//! pairing scan, dictation, notification and file-pick requests through
//! `crate::bridge`, copied text through `sp_ui_phone_take_copy` (the shell
//! owns the pasteboard), the rendered page of a document through the web
//! pane (`crate::pane`), and the
//! instance address and preferences are kept in a JSON file in the app's
//! container; the credential itself is in the mobile core's Keychain vault.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::sync::{Arc, Mutex};

use systemprompt_mobile::{App, SignInOptions};
use systemprompt_ui_phone::model::SignInStage;
use systemprompt_ui_phone::{Client, DevicePlatform, HapticKind, PhoneState};

use crate::abi::{SpHost, SpHostConfig, text_in};
use crate::facts::{Device, SpPhoneFacts, person_sign_in};
use crate::keyboard::KeyboardMotion;

pub const REDIRECT: &str = "io.systemprompt.mobile:/sign-in";

static URLS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HAPTICS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static KEYBOARD_MOTION: Mutex<Option<KeyboardMotion>> = Mutex::new(None);
static RETURNS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_open_url(url: *const c_char) {
    if let Ok(mut returns) = RETURNS.lock() {
        returns.push(text_in(url));
    }
}

fn poll(
    state: &mut PhoneState,
    seconds: f64,
    tx: &mut systemprompt_ui_components::theme::rune::Tx,
) -> bool {
    let returned = RETURNS
        .lock()
        .map(|mut r| std::mem::take(&mut *r))
        .unwrap_or_default();
    let mut any = !returned.is_empty();
    for url in returned {
        state.browser_returned(url);
    }
    let motion = KEYBOARD_MOTION.lock().ok().and_then(|mut m| m.take());
    if let Some(motion) = motion {
        match u32::try_from(motion.curve.uikit_raw()) {
            Ok(curve) => {
                state.set_keyboard_motion(motion.duration as f32, curve);
                any = true;
            },
            Err(error) => tracing::warn!(%error, "the keyboard's animation curve is out of range"),
        }
    }
    any |= crate::bridge::deliver(state);
    let spec_poll = systemprompt_ui_phone::spec().poll;
    let polled = spec_poll.is_some_and(|p| p(state, seconds, tx));
    crate::bridge::note_theme(state);
    polled || any
}

pub fn take_urls() -> Vec<String> {
    URLS.lock()
        .map(|mut urls| std::mem::take(&mut *urls))
        .unwrap_or_default()
}

pub fn note_keyboard_motion(motion: KeyboardMotion) {
    if let Ok(mut slot) = KEYBOARD_MOTION.lock() {
        *slot = Some(motion);
    }
}

pub fn take_haptics() -> Vec<u8> {
    HAPTICS
        .lock()
        .map(|mut codes| std::mem::take(&mut *codes))
        .unwrap_or_default()
}

/// The iPhone as the phone shell sees it.
///
/// What the shell keeps through it is the instance address to restore and the
/// preferences, not a credential (the mobile core keeps that in the Keychain),
/// so it is a JSON file in the app's container that survives a restart.
#[derive(Debug, Default)]
pub struct IosDevice {
    file: Option<std::path::PathBuf>,
    kept: Mutex<BTreeMap<String, String>>,
    // Why: the last text copied, until the shell takes it for the pasteboard.
    copied: Mutex<Option<String>>,
}

impl IosDevice {
    #[must_use]
    pub fn in_dir(dir: &std::path::Path) -> Self {
        let file = dir.join("device.json");
        let kept = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
                tracing::warn!(%error, "device.json is unreadable; starting from nothing kept");
                BTreeMap::new()
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => {
                tracing::warn!(%error, "device.json could not be read");
                BTreeMap::new()
            },
        };
        Self {
            file: Some(file),
            kept: Mutex::new(kept),
            copied: Mutex::new(None),
        }
    }

    #[must_use]
    pub fn take_copied(&self) -> Option<String> {
        self.copied.lock().ok()?.take()
    }

    // Why: written beside the file and moved over it in one step, so a write
    // that stops part way never leaves a half file that reads as nothing kept.
    fn save(&self, kept: &BTreeMap<String, String>) -> bool {
        let Some(file) = &self.file else {
            return true;
        };
        let Ok(bytes) = serde_json::to_vec(kept) else {
            return false;
        };
        let partial = file.with_extension("json.partial");
        std::fs::write(&partial, bytes).is_ok() && std::fs::rename(&partial, file).is_ok()
    }
}

impl DevicePlatform for IosDevice {
    fn read_kept(&self, key: &str) -> Option<String> {
        self.kept.lock().ok()?.get(key).cloned()
    }

    fn write_kept(&self, key: &str, value: &str) -> bool {
        let Ok(mut kept) = self.kept.lock() else {
            return false;
        };
        kept.insert(key.to_owned(), value.to_owned());
        self.save(&kept)
    }

    fn request_push_token(&self) {
        crate::bridge::request(crate::bridge::REQUEST_PUSH_TOKEN);
    }

    fn request_pairing_scan(&self) {
        crate::bridge::request(crate::bridge::REQUEST_PAIRING_SCAN);
    }

    fn start_dictation(&self) {
        crate::bridge::request(crate::bridge::REQUEST_DICTATION_START);
    }

    fn stop_dictation(&self) {
        crate::bridge::request(crate::bridge::REQUEST_DICTATION_STOP);
    }

    fn request_push_permission(&self) {
        crate::bridge::request(crate::bridge::REQUEST_PUSH_PERMISSION);
    }

    fn open_notification_settings(&self) {
        crate::bridge::request(crate::bridge::REQUEST_NOTIFICATION_SETTINGS);
    }

    fn open_url(&self, url: &str) {
        if let Ok(mut urls) = URLS.lock() {
            urls.push(url.to_owned());
        }
    }

    fn haptic(&self, kind: HapticKind) {
        if let Ok(mut codes) = HAPTICS.lock() {
            codes.push(crate::haptics::phone_code(kind));
        }
    }

    fn pick_file(&self) -> bool {
        crate::bridge::request(crate::bridge::REQUEST_FILE_PICK);
        true
    }

    fn copy_text(&self, text: &str) -> bool {
        let Ok(mut copied) = self.copied.lock() else {
            return false;
        };
        *copied = Some(text.to_owned());
        self.haptic(HapticKind::Light);
        true
    }

    fn shows_pages(&self) -> bool {
        true
    }
}

fn follow_page(state: &PhoneState, pane: &mut crate::pane::Pane) {
    pane.follow(state.page_pane());
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_create(
    config: *const SpHostConfig,
    data_dir: *const c_char,
    facts: *const SpPhoneFacts,
) -> *mut SpHost {
    // Why: discard-ok: a second install finds one in place; the mobile core
    // reports why a call failed through tracing, which Xcode shows on stderr.
    let _installed = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .try_init();
    let mut spec = systemprompt_ui_phone::spec();
    spec.poll = Some(poll);
    let dir = std::path::PathBuf::from(text_in(data_dir));
    let viewport = {
        // SAFETY: the caller passes a valid config or null.
        let Some(config) = (unsafe { config.as_ref() }) else {
            return std::ptr::null_mut();
        };
        (config.width, config.height)
    };
    let device = Device::read(facts);
    let opened = App::with_data_dir(device.facts(), &dir);
    let presence = opened.as_ref().ok().map(Arc::clone);
    let ios = Arc::new(if opened.is_ok() {
        IosDevice::in_dir(&dir)
    } else {
        IosDevice::default()
    });
    let platform: Arc<dyn DevicePlatform> = Arc::<IosDevice>::clone(&ios);
    let state = match opened {
        Ok(app) => {
            let client = Client::new(
                app,
                platform,
                SignInOptions {
                    redirect: REDIRECT.to_owned(),
                    device_name: Some(device.name),
                    managed: None,
                    person: person_sign_in(),
                },
            );
            PhoneState::new(viewport, client)
        },
        // Why: a phone whose core did not open says so on the sign-in
        // card rather than offering a sign-in no intent can reach.
        Err(error) => {
            tracing::warn!(%error, "the mobile core did not open");
            let mut offline = PhoneState::offline(viewport, platform);
            offline.signin = SignInStage::Unavailable {
                cause: systemprompt_ui_phone::bind::Failure::of(&error).text(offline.locale),
            };
            offline
        },
    };
    // SAFETY: the caller upholds `abi::create`'s contract.
    let host = unsafe { crate::abi::create(config, &spec, state, Some(follow_page)) };
    // SAFETY: `host` is null or the live host `create` just made, used on
    // the main thread only.
    if let Some(mounted) = unsafe { host.as_mut() } {
        mounted.app = presence;
        mounted.device = Some(ios);
    }
    host
}

// Why: the mobile core pauses its live streams in the background and opens
// them again in the foreground; the shell calls this from the app's
// background and foreground notifications.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_presence(host: *mut SpHost, foreground: bool) {
    // SAFETY: the caller passes a live host from `sp_ui_phone_create` or
    // null, on the main thread.
    let Some(app) = (unsafe { host.as_ref() }).and_then(|host| host.app.as_ref()) else {
        return;
    };
    if foreground {
        app.foreground();
    } else {
        app.background();
    }
}
