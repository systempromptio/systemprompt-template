//! The C ABI the Swift shell calls: lifecycle, frames and input.
//!
//! Every function runs on the main thread; a host pointer comes from a
//! `*_create` entry (`sp_ui_spike_create`, or another app's) and goes back
//! through `sp_ui_host_free`. Strings in are NUL-terminated UTF-8; strings out
//! are freed with `sp_ui_string_free`. Text input is in `abi_text`; queries and
//! settings are in `abi_out`.

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::Arc;

use systemprompt_ui_components::theme::rune::{AppSpec, TouchPhase, Waker};

use crate::host::{self, Config, Driver, Input, Probe};

systemprompt_ui_components::opaque_debug!(SpHost);

/// An app mounted on a layer, behind the pointer the shell holds.
pub struct SpHost {
    pub(crate) driver: Box<dyn Driver>,
    // Why: the phone's mobile core, told when the app goes to and from the
    // background; none for the spike.
    pub(crate) app: Option<Arc<systemprompt_mobile::App>>,
    // Why: the phone's device, whose copied text the shell takes for the
    // pasteboard; none for the spike.
    pub(crate) device: Option<Arc<crate::phone::IosDevice>>,
}

#[repr(C)]
#[derive(Debug)]
pub struct SpHostConfig {
    pub layer: *mut c_void,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub dark: bool,
    pub wake: Option<unsafe extern "C" fn(*mut c_void)>,
    pub wake_ctx: *mut c_void,
}

/// One frame's outcome and the focus the shell follows.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct SpFrame {
    pub drew: bool,
    pub animating: bool,
    pub wake_after: f64,
    pub cpu_us: u64,
    pub focus_generation: u32,
    pub focus_moved: bool,
    pub editable: bool,
    pub secure: bool,
    pub multiline: bool,
    pub search: bool,
}

thread_local! {
    static LAST_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct WakeCtx {
    call: unsafe extern "C" fn(*mut c_void),
    ctx: *mut c_void,
}

// SAFETY: the shell's wake callback only schedules work on the main queue, so
// it may be called from any thread with its context.
unsafe impl Send for WakeCtx {}
// SAFETY: as above; the callback does not touch the context unsynchronised.
unsafe impl Sync for WakeCtx {}

impl WakeCtx {
    fn fire(&self) {
        // SAFETY: the shell keeps `ctx` alive for as long as the host lives.
        unsafe { (self.call)(self.ctx) }
    }
}

pub(crate) fn text_in(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: every caller's contract makes `text` a NUL-terminated string.
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

pub(crate) fn text_out(text: &str) -> *mut c_char {
    CString::new(text.replace('\0', "")).map_or(std::ptr::null_mut(), CString::into_raw)
}

pub(crate) unsafe fn create<S: 'static>(
    config: *const SpHostConfig,
    spec: &AppSpec<S>,
    state: S,
    probe: Option<Probe<S>>,
) -> *mut SpHost {
    // SAFETY: the caller passes a valid config or null.
    let Some(config) = (unsafe { config.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let wake: Waker = match config.wake {
        Some(call) => {
            let ctx = WakeCtx {
                call,
                ctx: config.wake_ctx,
            };
            Arc::new(move || ctx.fire())
        },
        None => Arc::new(|| {}),
    };
    let mount = Config {
        layer: config.layer,
        viewport: (config.width, config.height),
        scale: config.scale,
        dark: config.dark,
        wake,
    };
    // SAFETY: the caller upholds `host::mount`'s contract.
    match unsafe { host::mount(mount, spec, state, probe) } {
        Ok(driver) => Box::into_raw(Box::new(SpHost {
            driver,
            app: None,
            device: None,
        })),
        Err(error) => {
            LAST_ERROR.with(|slot| *slot.borrow_mut() = Some(error));
            std::ptr::null_mut()
        },
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_prewarm(metal: bool) {
    host::choose_backend(metal);
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_last_error() -> *mut c_char {
    LAST_ERROR
        .with(|slot| slot.borrow_mut().take())
        .map_or(std::ptr::null_mut(), |error| text_out(&error))
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_string_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: `text` came from `CString::into_raw` in `text_out`.
        drop(unsafe { CString::from_raw(text) });
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_host_free(host: *mut SpHost) {
    if !host.is_null() {
        // SAFETY: `host` came from `Box::into_raw` in `create`.
        drop(unsafe { Box::from_raw(host) });
    }
}

pub(crate) fn with<R>(host: *mut SpHost, fallback: R, f: impl FnOnce(&mut dyn Driver) -> R) -> R {
    // SAFETY: every entry's contract makes `host` a live pointer from `create`
    // used on the main thread only, so no other reference to it exists.
    match unsafe { host.as_mut() } {
        Some(host) => f(host.driver.as_mut()),
        None => fallback,
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_frame(host: *mut SpHost, out: *mut SpFrame) {
    let report = with(host, SpFrame::default(), |driver| {
        let (frame, moved) = driver.frame();
        let (focus, generation) = driver.focus();
        SpFrame {
            drew: frame.drew,
            animating: frame.animating,
            wake_after: frame.wake_after_secs.unwrap_or(-1.0),
            cpu_us: frame.cpu_us,
            focus_generation: generation,
            focus_moved: moved,
            editable: focus.editable,
            secure: focus.secure,
            multiline: focus.multiline,
            search: focus.search,
        }
    });
    // SAFETY: the caller passes writable memory for one `SpFrame` or null.
    if let Some(out) = unsafe { out.as_mut() } {
        *out = report;
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_resize(
    host: *mut SpHost,
    width: f32,
    height: f32,
    scale: f32,
) {
    with(host, (), |driver| driver.resize((width, height), scale));
}

/// One touch: `phase` 0 began, 1 moved, 2 ended, 3 cancelled; `x` and `y`
/// in view points; `time` in seconds on a steady clock (`UITouch.timestamp`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpTouch {
    pub id: u64,
    pub phase: u8,
    pub x: f32,
    pub y: f32,
    pub time: f64,
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_touch(host: *mut SpHost, touch: *const SpTouch) {
    // SAFETY: the caller passes a valid touch or null.
    let Some(touch) = (unsafe { touch.as_ref() }).copied() else {
        return;
    };
    let phase = match touch.phase {
        0 => TouchPhase::Started,
        1 => TouchPhase::Moved,
        2 => TouchPhase::Ended,
        _ => TouchPhase::Cancelled,
    };
    with(host, (), |driver| {
        driver.input(Input::Touch {
            id: touch.id,
            phase,
            at: (touch.x, touch.y),
            time: touch.time,
        });
    });
}
