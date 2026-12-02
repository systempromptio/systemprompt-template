//! The Android host: the phone shell (`systemprompt-ui-phone`) behind Rune's
//! Android entry, in the one shared library the app loads.
//! `io.systemprompt.mobile.MainActivity` (over `dev.rune.RuneActivity`) loads
//! it; `android_main!` hands it the run each time the activity makes its view.
//! The library also carries the binding library (`systemprompt-mobile-app`),
//! so the Kotlin the activity calls and the shell share one `App`.
//!
//! The shell's spec is mounted as it is, with three seams: its setup also
//! keeps the waker and the device's reduce-motion setting, its poll first
//! takes what the device sent (`live`, `device`) and then runs the shell's
//! own, and its view reports the surface's size to the state, since Rune hands
//! the Android surface to the runtime and not to the app. The safe area and the
//! keyboard inset need no seam: Rune's Android platform sets both on the
//! runtime, and the shell reads them from `Cx`.
// Why: Java reaches this library through a JNI export found by its unmangled
// name, and the GPU choice reads bionic's system properties and writes the
// environment before Rune starts: an FFI boundary Rust cannot express safely.
// Each block names its SAFETY.
#![cfg_attr(
    target_os = "android",
    expect(
        unsafe_code,
        reason = "the JNI export and bionic calls are an FFI boundary"
    )
)]

pub mod device;
pub mod gpu;
pub mod launch;
pub mod live;
pub mod motion;

use std::sync::{Arc, OnceLock};

use systemprompt_ui_components::theme::rune::{self, App, Cx, El, Tx, Waker};
use systemprompt_ui_phone::PhoneState;

pub const TITLE: &str = "Enterprise Demo";

// Why: the shell spec's own setup and poll, which the host's run inside.
#[derive(Clone, Copy)]
struct Shell {
    setup: Option<fn(&mut PhoneState, Waker)>,
    poll: Option<fn(&mut PhoneState, f64, &mut Tx) -> bool>,
}

static SHELL: OnceLock<Shell> = OnceLock::new();

fn setup(state: &mut PhoneState, waker: Waker) {
    live::keep_waker(Arc::clone(&waker));
    state.set_reduced_motion(motion::reported() == Some(true));
    if let Some(shell_setup) = SHELL.get().and_then(|shell| shell.setup) {
        shell_setup(state, waker);
    }
}

// Why: the device's events land before the shell's poll, so a scanned code
// or a route is in the state the shell's intents and snapshots then meet.
fn poll(state: &mut PhoneState, seconds: f64, tx: &mut Tx) -> bool {
    let attached = live::attach(state, tx);
    let received = live::receive(state);
    device::flush(tx);
    let shell = SHELL
        .get()
        .and_then(|shell| shell.poll)
        .is_some_and(|shell_poll| shell_poll(state, seconds, tx));
    shell || attached || received
}

fn view(state: &PhoneState, cx: &mut Cx<PhoneState>) -> El {
    systemprompt_ui_phone::view::view(state, cx).on_layout(|s: &mut PhoneState, rect: [f32; 4]| {
        let size = (rect[2], rect[3]);
        if size.0 > 0.0 && size.1 > 0.0 && s.viewport != size {
            s.set_viewport(size);
        }
    })
}

pub fn start() {
    gpu::apply();
    let mut spec = systemprompt_ui_phone::spec();
    if SHELL
        .set(Shell {
            setup: spec.setup,
            poll: spec.poll,
        })
        .is_err()
    {
        tracing::debug!("the activity made its view again; the shell's spec is kept");
    }
    spec.title = TITLE;
    spec.setup = Some(setup);
    spec.poll = Some(poll);
    spec.view = view;
    let app = App::new(spec);
    let handle = app.handle();
    motion::Live::install(handle);
    app.run();
}

// Why: the binding library is linked as an ordinary Rust library, and a
// linker keeps only what something refers to; this refers to its exported
// functions (and through them to core's) so the one library carries them.
systemprompt_mobile_app::uniffi_reexport_scaffolding!();

// Why: MainActivity.nativeReducedMotion(Boolean), found by its JNI name,
// carries the device's reduce-motion setting on every resume.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_systemprompt_mobile_MainActivity_nativeReducedMotion(
    _env: *mut std::ffi::c_void,
    _this: *mut std::ffi::c_void,
    reduced: u8,
) {
    let sent = motion::Live::send(reduced != 0);
    tracing::debug!(
        reduced = reduced != 0,
        sent,
        "resume reported reduced motion"
    );
}

rune::android_main!(start);
