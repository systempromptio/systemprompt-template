//! The appearance section: the colour scheme and, when the host offers it,
//! the brand. A change lands
//! at once (the host swaps the tokens and the colours spring on the control
//! token), shows Saving while it is written, and on a refusal goes back with
//! the cause under the control.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::choice::{Choices, choices};
use super::save::{in_flight, refusal};
use super::{SettingsHost, SettingsIntent, SettingsModel, ThemeChoice, strings};

const SCHEMES: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

// Why: the save's state sits directly under the choices it is about, so
// Saving and a rollback read with the control at every width.
fn control(t: &Tokens, key: &str, control: El, model: &SettingsModel<'_>, size: SizeClass) -> El {
    let state = model.saves.get(key);
    col()
        .key(format!("{key}-control"))
        .w_full()
        .gap(t.layout.space.xs)
        .child(control)
        .children(in_flight(t, model, key, &state, size))
        .children(refusal(t, key, &state, size))
}

pub(super) fn appearance<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let scheme = choices(
        t,
        Choices {
            key: "scheme",
            label: strings::THEME,
            options: SCHEMES
                .iter()
                .map(|c| (strings::theme(*c).to_owned(), SettingsIntent::SetTheme(*c)))
                .collect(),
            selected: SCHEMES.iter().position(|c| *c == model.theme),
        },
        size,
        host.send,
    );
    let brand = model.offers.brand.then(|| {
        let brand = choices(
            t,
            Choices {
                key: "brand",
                label: strings::BRAND,
                options: Embedded::ALL
                    .iter()
                    .map(|b| {
                        (
                            UiTheme::embedded(*b).name().to_owned(),
                            SettingsIntent::SetBrand(*b),
                        )
                    })
                    .collect(),
                selected: Embedded::ALL.iter().position(|b| *b == model.brand),
            },
            size,
            host.send,
        );
        control(t, "brand", brand, model, size)
    });
    col()
        .key("appearance")
        .w_full()
        .gap(t.layout.space.lg)
        .child(control(t, "scheme", scheme, model, size))
        .children(brand)
}
