//! The about section: the version, the build and the core it runs on, and
//! a copy of them for a support request.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::account::fact;
use super::layout::card;
use super::strings::Words;
use super::{SettingsHost, SettingsIntent, SettingsModel};
use crate::governance::{icon_hit, icon_size};

pub(super) fn about<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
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
                fact(
                    (t, l),
                    "fact-version",
                    Words::Version.text(l),
                    &a.version,
                    size,
                ),
                fact((t, l), "fact-build", Words::Build.text(l), &a.build, size),
                fact((t, l), "fact-core", Words::Core.text(l), &a.core, size),
            ],
        ))
        .child(
            IconButtonProps::new("copy-diagnostics", &glyphs::COPY, Words::Copy.text(l))
                .kind(IconButtonKind::Ghost)
                .size(icon_size(size))
                .view(t, move |st: &mut S| {
                    send(st, SettingsIntent::CopyDiagnostics);
                })
                .min_w(icon_hit(t, size))
                .min_h(icon_hit(t, size)),
        )
}
