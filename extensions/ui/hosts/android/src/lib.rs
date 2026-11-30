//! The Android host: the phone shell behind Rune's Android entry, in the
//! one shared library the app loads. `io.systemprompt.mobile.MainActivity`
//! (over `dev.rune.RuneActivity`) loads it; `android_main!` hands it the
//! run each time the activity makes its view. The library also carries the
//! binding library (`systemprompt-mobile-app`), so the Kotlin the activity
//! calls and the shell share one copy of the shared state.

pub mod approvals_feed;
pub mod chat_feed;
pub mod feed;
pub mod gate_feed;
pub mod gpu;
pub mod inbox_feed;
pub mod motion;
pub mod runs_feed;
pub mod schedules_feed;

use systemprompt_ui_views::components::theme::rune::{self, App, AppSpec, Cx, El};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, install};
use systemprompt_ui_views::phone::{self, PhoneShell};

pub const TITLE: &str = "Enterprise Demo";
pub const SIZE: (f32, f32) = (360.0, 800.0);

fn view(shell: &PhoneShell, cx: &mut Cx<PhoneShell>) -> El {
    motion::follow_host(cx, shell.reduced_motion);
    phone::view(shell, cx)
}

pub fn start() {
    gpu::apply();
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    install(theme);
    let app = App::new(AppSpec::<PhoneShell> {
        fonts: theme.fonts(),
        families: theme.families(),
        on_key: Some(phone::on_key),
        poll: Some(feed::perform),
        ..AppSpec::new(TITLE, SIZE, PhoneShell::default, view)
    });
    motion::Live::install(app.handle());
    feed::start(&app.handle());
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
    eprintln!(
        "systemprompt-ui: resume reported reduced motion {}, sent {sent}",
        reduced != 0
    );
}

rune::android_main!(start);
