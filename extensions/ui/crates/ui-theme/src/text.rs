//! The reader's text preferences over the brand's type: an interface face,
//! a code face and a size step. Each choice is laid over whichever brand and
//! colours are current; the brand's own token cache is never touched, so
//! clearing the preferences hands back the brand's tokens exactly. A chosen
//! family leads a list that ends in the theme's own, so a face the system
//! lacks falls back to the theme's rather than to a stranger's.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use rune::{Family, TextStyle};
use rune_kit::Type;

use crate::ext::{Headings, Tokens};
use crate::fixed::{TEXT_STEP_MAX, TEXT_STEP_MIN, TEXT_STEP_RATIO};
use crate::kit::Families;
use crate::theme::{MONO_SLOT, UiTheme};

/// What the reader chose for text. `None` and a step of 0 are the theme's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct TextPrefs {
    pub ui_family: Option<String>,
    pub code_family: Option<String>,
    pub size_step: i8,
}

impl TextPrefs {
    fn normalised(self) -> Self {
        Self {
            ui_family: family(self.ui_family),
            code_family: family(self.code_family),
            size_step: self.size_step.clamp(TEXT_STEP_MIN, TEXT_STEP_MAX),
        }
    }
}

// Why: a family name is one entry of a CSS list here, so quotes and commas
// are dropped; what is left blank is the theme's own.
fn family(name: Option<String>) -> Option<String> {
    name.map(|n| n.replace(['"', ','], "").trim().to_owned())
        .filter(|n| !n.is_empty())
}

struct Built {
    theme: &'static UiTheme,
    dark: bool,
    srgb: bool,
    prefs: TextPrefs,
    tokens: &'static Tokens,
}

static ACTIVE: RwLock<Option<Arc<TextPrefs>>> = RwLock::new(None);
static BUILT: Mutex<Vec<Built>> = Mutex::new(Vec::new());
static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

// Why: the next `current().tokens(dark)` reads the new choice; the theme's
// defaults clear it, so the brand's own cache answers again.
pub fn set_text(prefs: TextPrefs) {
    let prefs = prefs.normalised();
    let chosen = (prefs != TextPrefs::default()).then(|| Arc::new(prefs));
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = chosen;
}

#[must_use]
pub fn text() -> TextPrefs {
    chosen().map(|p| (*p).clone()).unwrap_or_default()
}

// Why: read on every `tokens` call, so the choice is shared, not copied;
// `None` is the theme's own text.
pub(crate) fn chosen() -> Option<Arc<TextPrefs>> {
    ACTIVE
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

// Why: Rune names a family by `&'static str`; each list is leaked once and
// kept, and the lists a person picks from are bounded.
fn name(list: String) -> &'static str {
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = names.iter().find(|n| **n == list) {
        return found;
    }
    let leaked: &'static str = Box::leak(list.into_boxed_str());
    names.push(leaked);
    leaked
}

pub(crate) fn families(prefs: &TextPrefs, ui: &'static str, brand: &'static str) -> Families {
    let ui = prefs.ui_family.as_deref().map_or(Family::Named(ui), |f| {
        Family::Named(name(format!("\"{f}\", {ui}")))
    });
    let mono = prefs
        .code_family
        .as_deref()
        .map_or(Family::SystemMono, |f| {
            Family::Named(name(format!("\"{f}\", {MONO_SLOT}")))
        });
    Families {
        ui,
        brand: Family::Named(brand),
        mono,
        scale: TEXT_STEP_RATIO.powi(i32::from(prefs.size_step)),
    }
}

// Why: tokens under a choice, built once per theme, scheme, blend and
// choice, and kept for the process as the brand's are.
pub(crate) fn cached(
    theme: &'static UiTheme,
    (dark, srgb): (bool, bool),
    prefs: &TextPrefs,
    build: impl FnOnce() -> Tokens,
) -> &'static Tokens {
    let mut cache = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = cache.iter().find(|b| {
        std::ptr::eq(b.theme, theme) && b.dark == dark && b.srgb == srgb && b.prefs == *prefs
    }) {
        return found.tokens;
    }
    let tokens: &'static Tokens = Box::leak(Box::new(build()));
    cache.push(Built {
        theme,
        dark,
        srgb,
        prefs: prefs.clone(),
        tokens,
    });
    tokens
}

// Why: every role moves by the same factor, its leading with it, so the
// ramp keeps its proportions at every step.
fn sized(style: &mut TextStyle, k: f32) {
    style.size *= k;
    style.line_height *= k;
}

pub(crate) fn scale_type(ty: &mut Type, k: f32) {
    for style in [
        &mut ty.ui,
        &mut ty.ui_medium,
        &mut ty.ui_compact,
        &mut ty.small,
        &mut ty.small_medium,
        &mut ty.body,
        &mut ty.body_medium,
        &mut ty.text_small,
        &mut ty.text_small_medium,
        &mut ty.text_xsmall,
        &mut ty.text_xsmall_medium,
        &mut ty.mono,
    ] {
        sized(style, k);
    }
}

pub(crate) fn scale_headings(h: &mut Headings, k: f32) {
    for style in [
        &mut h.title,
        &mut h.heading,
        &mut h.display,
        &mut h.prose,
        &mut h.wordmark,
    ] {
        sized(style, k);
    }
}
