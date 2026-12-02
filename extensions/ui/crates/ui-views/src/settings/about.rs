//! The about section: the version, the build and the core it runs on, and
//! a copy of them for a support request.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::account::fact;
use super::layout::card;
use super::{SettingsHost, SettingsIntent, SettingsModel, strings};
use crate::governance::{icon_hit, icon_size};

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
        .child(card(
            t,
            "about",
            None,
            vec![
                fact(t, "fact-version", strings::VERSION, &a.version, size),
                fact(t, "fact-build", strings::BUILD, &a.build, size),
                fact(t, "fact-core", strings::CORE, &a.core, size),
            ],
        ))
        .child(
            IconButtonProps::new("copy-diagnostics", &glyphs::COPY, strings::COPY)
                .kind(IconButtonKind::Ghost)
                .size(icon_size(size))
                .view(t, move |st: &mut S| {
                    send(st, SettingsIntent::CopyDiagnostics);
                })
                .min_w(icon_hit(t, size))
                .min_h(icon_hit(t, size)),
        )
}
