//! Android host: the spike view behind Rune's Android entry. Rune's Kotlin
//! activity loads this library, and `android_main!` hands it the run.

pub mod spike;

use systemprompt_ui_views::components::theme::rune::{self, App, AppSpec};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, install};

pub fn start() {
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    install(theme);
    App::new(AppSpec::<spike::State> {
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(
            spike::TITLE,
            spike::SIZE,
            spike::State::default,
            spike::view,
        )
    })
    .run();
}

rune::android_main!(start);
