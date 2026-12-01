//! The appearance section: the colour scheme and, when the host offers it,
//! the brand. With the host's preferences it adds the colour theme, the
//! layout, the conversation, text and motion, each a labelled group. A
//! change lands at once, shows Saving while it is written, and on a
//! refusal goes back with the cause under the control.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_components::typography;

use super::choice::{Choices, choices, dot};
use super::prefs::{ColourTheme, Pref, PrefsAccess, SettingsExtras};
use super::save::{in_flight, refusal};
use super::{
    SettingsHost, SettingsIntent, SettingsModel, ThemeChoice, appearance_layout, appearance_text,
    strings,
};
use crate::governance::touch_height;

const SCHEMES: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

// Why: the save's state sits directly under the choices it is about, so
// Saving and a rollback read with the control at every width.
pub(super) fn control(
    t: &Tokens,
    key: &str,
    control: El,
    model: &SettingsModel<'_>,
    size: SizeClass,
) -> El {
    let state = model.saves.get(key);
    col()
        .key(format!("{key}-control"))
        .w_full()
        .gap(t.layout.space.xs)
        .child(control)
        .children(in_flight(t, model, key, &state, size))
        .children(refusal(t, key, &state, size))
}

pub(super) fn group(t: &Tokens, key: &str, title: &str, size: SizeClass, rows: Vec<El>) -> El {
    col()
        .key(format!("group-{key}"))
        .role("group")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::section_title(t, size, title.to_owned())
                .key(format!("group-{key}-title"))
                .role("heading")
                .level(3)
                .label(title.to_owned()),
        )
        .children(rows)
}

fn swatch(t: &Tokens, key: &str, theme: &ColourTheme) -> El {
    let s = &t.layout.space;
    row()
        .key(format!("{key}-swatch"))
        .gap(s.xxs)
        .a11y_hidden()
        .children(theme.swatch.iter().enumerate().map(|(i, c)| {
            el().key(format!("{key}-swatch-{i}"))
                .size(s.sm, s.sm)
                .radius(t.layout.control_radius)
                .border(t.icons.stroke, t.kit.c.border_strong)
                .fill(*c)
        }))
}

fn colour_themes<S: 'static>(t: &Tokens, access: &PrefsAccess<'_, S>, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let set = access.set;
    let rows = access.themes.iter().enumerate().map(|(i, theme)| {
        let key = format!("colour-theme-{i}");
        let on = theme.id == access.prefs.colour_theme;
        let id = theme.id.clone();
        let item = row()
            .key(key.clone())
            .role("radio")
            .label(theme.name.clone())
            .checked(on)
            .focusable(true)
            .w_full()
            .min_h(touch_height(t, size))
            .px(s.sm)
            .gap(s.sm)
            .center_y()
            .radius(t.layout.control_radius)
            .hover_fill(k.c.hover)
            .on_press(move |st: &mut S| set(st, Pref::ColourTheme(id.clone())))
            .child(dot(t, format!("{key}-dot"), on))
            .child(swatch(t, &key, theme))
            .child(
                typography::body(t, size, theme.name.clone())
                    .grow(1.0)
                    .a11y_hidden(),
            );
        k.interactive(item)
            .focus_ring(s.xxs, s.none, k.c.border_focus)
    });
    col()
        .key("colour-theme")
        .role("radiogroup")
        .label(strings::COLOUR_THEME)
        .w_full()
        .gap(s.xxs)
        .focus_group()
        .child(
            typography::body_strong(t, size, strings::COLOUR_THEME)
                .key("colour-theme-label")
                .a11y_hidden(),
        )
        .children(rows)
}

fn brand<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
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
}

fn scheme<S: 'static>(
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
    control(t, "scheme", scheme, model, size)
}

pub(super) fn appearance<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    appearance_with(t, model, size, host, &SettingsExtras::default())
}

pub(super) fn appearance_with<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let page = col().key("appearance").w_full().gap(t.layout.space.lg);
    let Some(access) = &extras.prefs else {
        return page
            .child(scheme(t, model, size, host))
            .children(model.offers.brand.then(|| brand(t, model, size, host)));
    };
    let mut theme = vec![scheme(t, model, size, host)];
    if !access.themes.is_empty() {
        let list = colour_themes(t, access, size);
        theme.push(control(t, "colour-theme", list, model, size));
    }
    if access.brands_switchable {
        theme.push(brand(t, model, size, host));
    }
    page.child(group(t, "theme", strings::GROUP_THEME, size, theme))
        .child(appearance_layout::layout(t, model, access, size))
        .child(appearance_layout::conversation(t, model, access, size))
        .child(appearance_text::text(t, model, access, size))
        .child(appearance_text::motion(t, model, access, size))
}
