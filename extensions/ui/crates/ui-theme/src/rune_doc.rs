//! A resolved theme as the flat hex document `rune::Theme::from_value` reads:
//! one `#rrggbbaa` per colour role, named `group.name`, in each scheme, with
//! translucent roles authored for sRGB blending over `surface.app` (as the
//! site's CSS is).

use std::collections::BTreeMap;

use serde::Serialize;
use systemprompt_theme_decl::{ResolvedTheme, Role, SchemeName};

use crate::error::ThemeError;
use crate::reader::{PAGE, hex};

#[derive(Serialize)]
struct Document<'a> {
    name: &'a str,
    blend: Blend,
    light: BTreeMap<String, String>,
    dark: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct Blend {
    mode: &'static str,
    over: String,
}

fn scheme(theme: &ResolvedTheme, name: SchemeName) -> BTreeMap<String, String> {
    let roles = theme.scheme(name);
    Role::all()
        .into_iter()
        .map(|role| (role.to_string(), hex(roles.get(role).srgb)))
        .collect()
}

// JSON: Theme::from_value is Rune's loader and takes a parsed document; the
// document is built from the typed struct above, never by hand.
pub(crate) fn rune_theme(theme: &ResolvedTheme, dark: bool) -> Result<rune::Theme, ThemeError> {
    let document = Document {
        name: &theme.name,
        blend: Blend {
            mode: "srgb",
            over: PAGE.to_string(),
        },
        light: scheme(theme, SchemeName::Light),
        dark: scheme(theme, SchemeName::Dark),
    };
    let value = serde_json::to_value(&document).map_err(ThemeError::Parse)?;
    rune::Theme::from_value(&value, dark).map_err(ThemeError::Toolkit)
}
