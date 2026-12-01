//! The phone app on iOS: `sp_ui_phone_create` mounts the phone shell
//! (`systemprompt-ui-phone`) with a live client over the shared mobile core,
//! in place of the gate spike's view.
//!
//! The device side is [`IosDevice`]: addresses the shell asks to open go out
//! through `sp_ui_take_urls` with Rune's own URL requests, the push token,
//! pairing scan, dictation and notification requests through
//! `crate::bridge`, and the
//! instance address and preferences are kept in a JSON file in the app's
//! container; the credential itself is in the mobile core's Keychain vault.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::sync::{Arc, Mutex};

use systemprompt_mobile::{App, AppFacts, CleartextPolicy, MobilePlatform, SignInOptions};
use systemprompt_ui_phone::{Client, DevicePlatform, HapticKind, PhoneState};

use crate::abi::{SpHost, SpHostConfig, text_in};
use crate::keyboard::KeyboardMotion;

/// The redirect the instance sends the browser sign-in back to: the app id
/// as a URL scheme, registered in the app's Info.plist.
pub const REDIRECT: &str = "io.systemprompt.mobile:/sign-in";

static URLS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HAPTICS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static KEYBOARD_MOTION: Mutex<Option<KeyboardMotion>> = Mutex::new(None);
static RETURNS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The browser sign-in came back to the app's redirect address; the shell
/// takes it on its next poll. The Swift shell calls this from the scene's
/// open-URL callback, then wakes the display link.
///
/// # Safety
/// `url` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_open_url(url: *const c_char) {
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
        let curve = u32::try_from(motion.curve.uikit_raw()).unwrap_or_default();
        state.set_keyboard_motion(motion.duration as f32, curve);
        any = true;
    }
    any |= crate::bridge::deliver(state);
    let spec_poll = systemprompt_ui_phone::spec().poll;
    let polled = spec_poll.is_some_and(|p| p(state, seconds, tx));
    crate::bridge::note_theme(state);
    polled || any
}

/// The addresses the shell asked to open since the last call.
pub fn take_urls() -> Vec<String> {
    URLS.lock()
        .map(|mut urls| std::mem::take(&mut *urls))
        .unwrap_or_default()
}

/// The keyboard animation the Swift shell reported
/// (`sp_ui_set_keyboard_motion`), handed to the phone state
/// (`PhoneState::set_keyboard_motion`) on its next poll, before the inset it
/// belongs to is laid out.
pub fn note_keyboard_motion(motion: KeyboardMotion) {
    if let Ok(mut slot) = KEYBOARD_MOTION.lock() {
        *slot = Some(motion);
    }
}

/// The haptic codes (`crate::haptics`) the shell asked for since the last call.
pub fn take_haptics() -> Vec<u8> {
    HAPTICS
        .lock()
        .map(|mut codes| std::mem::take(&mut *codes))
        .unwrap_or_default()
}

/// The iPhone as the phone shell sees it. What the shell keeps through it
/// is the instance address to restore and the preferences, not a credential
/// (the mobile core keeps that in the Keychain), so it is a JSON file in the
/// app's container that survives a restart.
#[derive(Debug, Default)]
pub struct IosDevice {
    file: Option<std::path::PathBuf>,
    secrets: Mutex<BTreeMap<String, String>>,
}

impl IosDevice {
    /// The device keeping its values in `dir/device.json`.
    #[must_use]
    pub fn in_dir(dir: &std::path::Path) -> Self {
        let file = dir.join("device.json");
        let secrets = std::fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            file: Some(file),
            secrets: Mutex::new(secrets),
        }
    }

    fn save(&self, secrets: &BTreeMap<String, String>) -> bool {
        let Some(file) = &self.file else {
            return true;
        };
        serde_json::to_vec(secrets).is_ok_and(|bytes| std::fs::write(file, bytes).is_ok())
    }
}

impl DevicePlatform for IosDevice {
    fn read_secret(&self, key: &str) -> Option<String> {
        self.secrets.lock().ok()?.get(key).cloned()
    }

    fn write_secret(&self, key: &str, value: &str) -> bool {
        let Ok(mut secrets) = self.secrets.lock() else {
            return false;
        };
        secrets.insert(key.to_owned(), value.to_owned());
        self.save(&secrets)
    }

    fn delete_secret(&self, key: &str) {
        if let Ok(mut secrets) = self.secrets.lock() {
            secrets.remove(key);
            self.save(&secrets);
        }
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
}

fn facts() -> AppFacts {
    AppFacts {
        app_id: "io.systemprompt.mobile".to_owned(),
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        platform: MobilePlatform::Ios,
        os_version: "26".to_owned(),
        cleartext: CleartextPolicy {
            allowed_hosts: vec!["127.0.0.1".to_owned(), "localhost".to_owned()],
        },
    }
}

/// Mounts the phone shell on the shell's layer, its data under `data_dir`;
/// null on failure (`sp_ui_last_error` says why).
///
/// # Safety
/// As `abi::create`: `config` is valid and its layer outlives the host;
/// `data_dir` is a NUL-terminated path or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_create(
    config: *const SpHostConfig,
    data_dir: *const c_char,
) -> *mut SpHost {
    // The mobile core reports why a call failed through tracing; the
    // simulator and Xcode show stderr.
    let _ = tracing_subscriber::fmt()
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
    let state = match App::with_data_dir(facts(), &dir) {
        Ok(app) => {
            let device: Arc<dyn DevicePlatform> = Arc::new(IosDevice::in_dir(&dir));
            let client = Client::new(
                app,
                device,
                SignInOptions {
                    redirect: REDIRECT.to_owned(),
                    device_name: Some("iPhone".to_owned()),
                    managed: None,
                },
            );
            PhoneState::new(viewport, client)
        },
        Err(error) => {
            eprintln!("systemprompt-ui: the mobile core did not open: {error}");
            PhoneState::offline(viewport, Arc::new(IosDevice::default()))
        },
    };
    // SAFETY: the caller upholds `abi::create`'s contract.
    unsafe { crate::abi::create(config, &spec, state) }
}
