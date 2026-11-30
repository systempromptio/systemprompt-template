//! Android host: the spike view behind Rune's Android entry. Rune's Kotlin
//! activity loads this library, and `android_main!` hands it the run.

pub mod detail;
pub mod gpu;
pub mod motion;
pub mod spike;

use systemprompt_ui_components::theme::rune::{self, App, AppSpec};
use systemprompt_ui_components::theme::{Embedded, UiTheme, install};

pub fn start() {
    gpu::apply();
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    install(theme);
    let app = App::new(AppSpec::<spike::State> {
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(
            spike::TITLE,
            spike::SIZE,
            spike::State::default,
            spike::view,
        )
    });
    motion::Live::install(app.handle());
    app.run();
}

// Why: SpikeActivity.nativeReducedMotion(Boolean), found by its JNI name,
// carries the device's reduce-motion setting on every resume.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_systemprompt_ui_spike_SpikeActivity_nativeReducedMotion(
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
