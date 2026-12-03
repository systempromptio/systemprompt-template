//! The about section: the version, the build and the core it runs on as
//! fact rows, and a labelled copy of them for a support request at the
//! card's trailing edge.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::account::fact;
use super::layout::card;
use super::strings::Words;
use super::{SettingsHost, SettingsIntent, SettingsModel};

pub(super) fn about<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let a = model.about;
    let send = host.send;
    let copy = ButtonProps::new("copy-diagnostics", Words::Copy.text(l))
        .kind(ButtonKind::Secondary)
        .glyph(&glyphs::COPY)
        .view(t, move |st: &mut S| {
            send(st, SettingsIntent::CopyDiagnostics);
        });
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
            row()
                .key("about-actions")
                .w_full()
                .center_y()
                .child(row().grow(1.0))
                .child(copy),
        )
}
