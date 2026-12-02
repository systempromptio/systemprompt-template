//! Colour themes switched at run time. A colour theme is a light and a dark
//! scheme of colour roles laid over the installed brand: the brand keeps its
//! mark, fonts, product name, radii, spacing, motion and extras, and only the
//! roles change. The set is embedded (`colour_set.rs`, written by
//! `scripts/ui/theme-import.py` from `extensions/ui/themes/colour`), and each
//! brand and colour pair is resolved and validated once, then kept for the
//! process, so a switch costs one lookup and the brand's own token cache is
//! never touched: going back to the brand's colours is the brand's tokens.

use std::sync::{Mutex, OnceLock, PoisonError, RwLock};

use rune::Color;
use serde::Deserialize;
use systemprompt_theme::Schemes;

use crate::colour_set::SET;
use crate::error::ThemeError;
use crate::strings;
use crate::theme::{UiTheme, base};

pub const BRAND_COLOURS: &str = "brand";

/// One choice in the colour theme list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColourTheme {
    pub id: &'static str,
    pub name: &'static str,
}

// Why: the file also carries its id and name for a reader; only the schemes
// are read, and `Schemes` refuses an unknown or missing role itself.
#[derive(Deserialize)]
struct Layer {
    schemes: Schemes,
}

struct Built {
    base: &'static UiTheme,
    id: &'static str,
    theme: &'static UiTheme,
}

static ACTIVE: RwLock<Option<&'static str>> = RwLock::new(None);
static BUILT: Mutex<Vec<Built>> = Mutex::new(Vec::new());

#[must_use]
pub fn colour_themes() -> &'static [ColourTheme] {
    static ALL: OnceLock<Vec<ColourTheme>> = OnceLock::new();
    ALL.get_or_init(|| {
        std::iter::once(ColourTheme {
            id: BRAND_COLOURS,
            name: strings::BRAND_COLOURS,
        })
        .chain(SET.iter().map(|&(id, name, _)| ColourTheme { id, name }))
        .collect()
    })
}

fn known(id: &str) -> Result<(&'static str, &'static str), ThemeError> {
    SET.iter()
        .find(|(known, _, _)| *known == id)
        .map(|(id, _, json)| (*id, *json))
        .ok_or_else(|| ThemeError::UnknownColourTheme(id.to_owned()))
}

#[expect(
    clippy::significant_drop_tightening,
    reason = "the guard covers the whole update on purpose"
)]
pub(crate) fn variant(base: &'static UiTheme, id: &str) -> Result<&'static UiTheme, ThemeError> {
    let (id, json) = known(id)?;
    let mut built = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = built
        .iter()
        .find(|b| std::ptr::eq(b.base, base) && b.id == id)
    {
        return Ok(found.theme);
    }
    let layer: Layer = serde_json::from_str(json).map_err(ThemeError::Parse)?;
    // Why: leaked once per brand and colour pair, as `UiTheme::load` leaks a
    // file, so views keep `&'static` tokens; the set is bounded.
    let theme: &'static UiTheme = Box::leak(Box::new(base.with_colours(layer.schemes)?));
    built.push(Built { base, id, theme });
    Ok(theme)
}

// Why: `None` or `BRAND_COLOURS` restores the brand's colours. The theme is
// built here, so an error comes back to the caller and leaves the current
// choice as it was.
pub fn set_colour_theme(id: Option<&str>) -> Result<(), ThemeError> {
    let chosen = match id.filter(|id| *id != BRAND_COLOURS) {
        None => None,
        Some(id) => {
            let (id, _) = known(id)?;
            variant(base(), id)?;
            Some(id)
        },
    };
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = chosen;
    Ok(())
}

#[must_use]
pub fn colour_theme() -> Option<&'static str> {
    *ACTIVE.read().unwrap_or_else(PoisonError::into_inner)
}

// Why: what `current` hands out: the chosen colours over the installed
// brand, or the brand itself; a pair that cannot be built (it was built once
// already when chosen) falls back to the brand.
pub(crate) fn layered(base: &'static UiTheme) -> &'static UiTheme {
    colour_theme()
        .and_then(|id| variant(base, id).ok())
        .unwrap_or(base)
}

// Why: ground, surface, accent and text of a colour theme over the
// installed brand, for the Settings list; an unknown id shows the brand's.
#[must_use]
pub fn swatch(id: &str, dark: bool) -> [Color; 4] {
    let base = base();
    let theme = if id == BRAND_COLOURS {
        base
    } else {
        variant(base, id).unwrap_or(base)
    };
    let c = &theme.tokens(dark).kit.c;
    [c.page, c.bg_base, c.bg_accent, c.text_base]
}
