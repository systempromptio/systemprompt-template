//! The appearance section: the colour scheme and, when the host offers it,
//! the brand. With the host's preferences it adds the colour theme, the
//! layout, the conversation, text and motion, each a labelled group. A
//! change lands at once, shows Saving while it is written, and on a
//! refusal goes back with the cause under the control.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_components::typography;

use super::choice::{Choices, bare, choices, dot};
use super::prefs::{ColourTheme, Pref, PrefsAccess, SettingsExtras};
use super::save::{in_flight, refusal};
use super::strings::{LookWords, look};
use super::{
    SettingsHost, SettingsIntent, SettingsModel, ThemeChoice, appearance_layout,
    appearance_sidebar, appearance_text,
};
use crate::governance::touch_height;

const SCHEMES: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

pub const LANGUAGE_KEY: &str = "language";

// Why: the save's state sits directly under the choices it is about, so
// Saving and a rollback read with the control at every width.
pub(super) fn control(
    t: &Tokens,
    key: &str,
    control: El,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
) -> El {
    let state = model.saves.get(key);
    col()
        .key(format!("{key}-control"))
        .w_full()
        .py(t.layout.space.sm)
        .gap(t.layout.space.xs)
        .child(control)
        .children(in_flight(t, (model, l), key, &state, size))
        .children(refusal((t, l), key, &state, size))
}

pub(super) fn group(t: &Tokens, key: &str, title: &str, _size: SizeClass, rows: Vec<El>) -> El {
    super::layout::card(t, key, Some(title), rows)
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

fn colour_themes<S: 'static>(
    (t, l): (&Tokens, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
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
        let item = if on {
            item.fill(t.colors.interaction_selected)
                .focus_selected(true)
        } else {
            item
        };
        k.interactive(item)
            .focus_ring(s.xxs, s.none, k.c.border_focus)
    });
    col()
        .key("colour-theme")
        .role("radiogroup")
        .label(LookWords::ColourTheme.text(l))
        .w_full()
        .gap(s.xxs)
        .focus_group()
        .child(
            typography::meta(t, size, LookWords::ColourTheme.text(l))
                .key("colour-theme-label")
                .a11y_hidden(),
        )
        .children(rows)
}

fn brand<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let brand = choices(
        t,
        Choices {
            key: "brand",
            label: LookWords::Brand.text(l),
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
    control(t, "brand", brand, (model, l), size)
}

fn scheme<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let scheme = choices(
        t,
        Choices {
            key: "scheme",
            label: LookWords::Scheme.text(l),
            options: SCHEMES
                .iter()
                .map(|c| (look::theme(l, *c).to_owned(), SettingsIntent::SetTheme(*c)))
                .collect(),
            selected: SCHEMES.iter().position(|c| *c == model.theme),
        },
        size,
        host.send,
    );
    control(t, "scheme", scheme, (model, l), size)
}

// Why: each language by its own name, so a person who cannot read the
// current one still finds theirs; a pick asks the host to save it.
fn language<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let pick = bare(
        t,
        Choices {
            key: LANGUAGE_KEY,
            label: LookWords::AppLanguage.text(l),
            options: Locale::ALL
                .iter()
                .map(|x| (x.endonym().to_owned(), SettingsIntent::SetLocale(*x)))
                .collect(),
            selected: Locale::ALL.iter().position(|x| *x == l),
        },
        &[],
        size,
        host.send,
    );
    let row = control(t, LANGUAGE_KEY, pick, (model, l), size);
    group(
        t,
        "language",
        LookWords::GroupLanguage.text(l),
        size,
        vec![row],
    )
}

pub(super) fn appearance_with<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let l = extras.locale;
    let ml = (model, l);
    let page = col().key("appearance").w_full().gap(t.layout.space.lg);
    let Some(access) = &extras.prefs else {
        let mut theme = vec![scheme(t, ml, size, host)];
        if model.offers.brand {
            theme.push(brand(t, ml, size, host));
        }
        return page
            .child(group(
                t,
                "theme",
                LookWords::GroupTheme.text(l),
                size,
                theme,
            ))
            .child(language(t, ml, size, host));
    };
    let mut theme = vec![scheme(t, ml, size, host)];
    if !access.themes.is_empty() {
        let list = colour_themes((t, l), access, size);
        theme.push(control(t, "colour-theme", list, ml, size));
    }
    if access.brands_switchable {
        theme.push(brand(t, ml, size, host));
    }
    page.child(group(
        t,
        "theme",
        LookWords::GroupTheme.text(l),
        size,
        theme,
    ))
    .child(language(t, ml, size, host))
    .child(appearance_layout::layout(t, ml, access, size))
    .children(appearance_sidebar::sidebar(t, ml, access, size))
    .child(appearance_layout::conversation(t, ml, access, size))
    .children(appearance_text::text(t, ml, access, size))
    .children(appearance_text::motion(t, ml, access, size))
}
