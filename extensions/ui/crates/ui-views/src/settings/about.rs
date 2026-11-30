//! The about section: the version, the build and the core it runs on, and
//! a copy of them for a support request.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::account::fact;
use super::{SettingsHost, SettingsIntent, SettingsModel, strings};
use crate::governance::touch_height;

pub(super) fn about<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let a = model.about;
    let send = host.send;
    col()
        .key("about")
        .w_full()
        .gap(t.layout.space.md)
        .child(
            col()
                .w_full()
                .child(fact(t, "fact-version", strings::VERSION, &a.version, size))
                .child(fact(t, "fact-build", strings::BUILD, &a.build, size))
                .child(fact(t, "fact-core", strings::CORE, &a.core, size)),
        )
        .child(
            ButtonProps::new("copy-diagnostics", strings::COPY)
                .kind(ButtonKind::Secondary)
                .view(t, move |st: &mut S| {
                    send(st, SettingsIntent::CopyDiagnostics)
                })
                .min_h(touch_height(t, size)),
        )
}
