//! A loaded theme: resolved, validated, handed to Rune once per scheme, and
//! turned into [`Tokens`] on first use for each scheme and blend mode.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use rune::Family;
use systemprompt_theme::{FontRole, ResolvedTheme, Schemes, ThemeDecl, resolve, validate};

use crate::accent::{self, InstallOptions};
use crate::colour;
use crate::error::ThemeError;
use crate::ext::Tokens;
use crate::fixed::INTERFACE_FAMILIES;
use crate::fonts::{Embedded, Faces};
use crate::kit::{self, Families};
use crate::reader::{Reader, declared};
use crate::rune_doc::rune_theme;
use crate::text::{self, TextPrefs};

// Why: Rune's name for the mono slot that loads the platform's monospaced
// font on first use (`Family::SystemMono`), for `AppSpec::families`.
pub const MONO_SLOT: &str = "ui-monospace";

/// One brand's theme, ready for a view to read.
#[derive(Debug)]
pub struct UiTheme {
    decl: ThemeDecl,
    resolved: ResolvedTheme,
    fonts: &'static [&'static [u8]],
    ui_family: String,
    brand_family: String,
    schemes: [rune::Theme; 2],
    tokens: [[OnceLock<Tokens>; 2]; 2],
    follows_accent: bool,
}

/// Which declared tokens the mapping read, over both schemes (gate G8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub declared: BTreeSet<String>,
    pub used: BTreeSet<String>,
}

impl Coverage {
    pub fn unused(&self) -> Vec<&str> {
        self.declared
            .difference(&self.used)
            .map(String::as_str)
            .collect()
    }

    pub fn undeclared(&self) -> Vec<&str> {
        self.used
            .difference(&self.declared)
            .map(String::as_str)
            .collect()
    }
}

static INSTALLED: OnceLock<&'static UiTheme> = OnceLock::new();

pub fn install(theme: &'static UiTheme) -> bool {
    INSTALLED.set(theme).is_ok()
}

// Why: `install` with what the host knows of the system, the accent first:
// set before the first tokens are built, which read it once per scheme.
pub fn install_with(theme: &'static UiTheme, options: &InstallOptions) -> bool {
    let accent = accent::set(options.system_accent);
    install(theme) && accent
}

// Why: the installed brand with the chosen colour theme over it
// (`set_colour_theme`), read again on every call so a switch shows on the
// next `tokens`.
pub fn current() -> &'static UiTheme {
    colour::layered(base())
}

pub(crate) fn base() -> &'static UiTheme {
    INSTALLED
        .get()
        .copied()
        .unwrap_or_else(|| UiTheme::embedded(Embedded::Systemprompt))
}

fn checked(decl: &ThemeDecl) -> Result<ResolvedTheme, ThemeError> {
    let resolved = resolve(decl).map_err(ThemeError::Resolve)?;
    // Why: a waived pair is the theme's accepted shortfall, so only the
    // report's violations refuse the load.
    let report = validate(&resolved);
    if report.is_clean() {
        Ok(resolved)
    } else {
        Err(ThemeError::Contrast(report.violations))
    }
}

impl UiTheme {
    pub fn from_json(source: &str, brand: Option<Embedded>) -> Result<Self, ThemeError> {
        let decl: ThemeDecl = serde_json::from_str(source).map_err(ThemeError::Parse)?;
        let resolved = checked(&decl)?;
        let faces = brand
            .or_else(|| Embedded::from_id(resolved.id.as_str()))
            .map_or_else(Faces::none, Embedded::faces);
        let declared = faces.css_list(resolved.ty.families.get(FontRole::Ui));
        let ui_family = interface_list(&declared);
        // Why: a brand that embeds no face (graphite declares the system
        // stack) has the platform's interface face as its brand face.
        let brand_family = if faces.files.is_empty() {
            ui_family.clone()
        } else {
            declared
        };
        let follows_accent = brand
            .or_else(|| Embedded::from_id(resolved.id.as_str()))
            .is_some_and(Embedded::follows_system_accent);
        Ok(Self {
            fonts: faces.files,
            ui_family,
            brand_family,
            schemes: [rune_theme(&resolved, false)?, rune_theme(&resolved, true)?],
            resolved,
            decl,
            tokens: Default::default(),
            follows_accent,
        })
    }

    // Why: this brand with another scheme set; everything but the colour
    // roles is the brand's. The brand's waivers name its own colours'
    // shortfalls, so they are dropped and the new colours must pass whole.
    pub(crate) fn with_colours(&self, schemes: Schemes) -> Result<Self, ThemeError> {
        let mut decl = self.decl.clone();
        decl.schemes = schemes;
        decl.waivers.clear();
        let resolved = checked(&decl)?;
        Ok(Self {
            fonts: self.fonts,
            ui_family: self.ui_family.clone(),
            brand_family: self.brand_family.clone(),
            schemes: [rune_theme(&resolved, false)?, rune_theme(&resolved, true)?],
            resolved,
            decl,
            tokens: Default::default(),
            follows_accent: false,
        })
    }

    // Why: this brand under one embedded colour theme, built once and kept;
    // what `set_colour_theme` installs and what a preview draws.
    pub fn coloured(&'static self, id: &str) -> Result<&'static Self, ThemeError> {
        colour::variant(self, id)
    }

    #[expect(clippy::panic, reason = "a build-time invariant")]
    pub fn embedded(brand: Embedded) -> &'static Self {
        static THEMES: [OnceLock<UiTheme>; Embedded::ALL.len()] =
            [const { OnceLock::new() }; Embedded::ALL.len()];
        let slot = &THEMES[Embedded::ALL
            .iter()
            .position(|b| *b == brand)
            .unwrap_or_default()];
        slot.get_or_init(|| {
            Self::from_json(brand.declaration(), Some(brand))
                .unwrap_or_else(|error| panic!("embedded theme {} is invalid: {error}", brand.id()))
        })
    }

    // Why: a theme loaded from disk lives as long as the process, as the
    // embedded ones do, so views can hold `&'static` tokens; it is leaked
    // once per load, and a process loads one.
    pub fn load(path: &Path) -> Result<&'static Self, ThemeError> {
        let source = std::fs::read_to_string(path).map_err(|source| ThemeError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(Box::leak(Box::new(Self::from_json(&source, None)?)))
    }

    pub fn id(&self) -> &str {
        self.resolved.id.as_str()
    }

    pub fn name(&self) -> &str {
        &self.resolved.name
    }

    pub fn digest(&self) -> &str {
        &self.resolved.digest
    }

    pub const fn resolved(&self) -> &ResolvedTheme {
        &self.resolved
    }

    pub const fn fonts(&self) -> &'static [&'static [u8]] {
        self.fonts
    }

    // Why: The sans and mono slots for `AppSpec::families`: the platform's
    // interface face, then the brand's own list.
    pub fn families(&self) -> (&str, &str) {
        (&self.ui_family, MONO_SLOT)
    }

    // Why: The brand's own family list, drawn only by the wordmark beside the
    // brand mark.
    pub fn brand_family(&self) -> &str {
        &self.brand_family
    }

    pub const fn toolkit_theme(&self, dark: bool) -> &rune::Theme {
        &self.schemes[dark as usize]
    }

    fn family_slots(&'static self) -> Families {
        Families {
            ui: Family::Named(&self.ui_family),
            brand: Family::Named(&self.brand_family),
            mono: Family::SystemMono,
            scale: 1.0,
        }
    }

    // Why: the reader's text choice (`set_text`) builds beside the brand's
    // cache; with none, the brand's own tokens.
    pub fn tokens(&'static self, dark: bool) -> &'static Tokens {
        let srgb = rune::theme::blends_srgb();
        let prefs = text::text();
        if prefs != TextPrefs::default() {
            let slots = text::families(&prefs, &self.ui_family, &self.brand_family);
            return text::cached(self, (dark, srgb), &prefs, || self.build(dark, srgb, slots));
        }
        self.tokens[usize::from(dark)][usize::from(srgb)]
            .get_or_init(|| self.build(dark, srgb, self.family_slots()))
    }

    fn build(&self, dark: bool, srgb: bool, families: Families) -> Tokens {
        rune::theme::with_blend(srgb, || {
            let reader = Reader::new(&self.resolved, self.toolkit_theme(dark), dark);
            kit::build(&reader, families, dark, self.accent())
        })
    }

    // Why: whether this theme takes the system's accent, and the accent it
    // takes: none unless both the theme follows and the host handed one.
    pub const fn follows_system_accent(&self) -> bool {
        self.follows_accent
    }

    fn accent(&self) -> Option<rune::Color> {
        accent::system_accent().filter(|_| self.follows_accent)
    }

    pub fn coverage(&'static self) -> Coverage {
        let mut used = BTreeSet::new();
        for dark in [false, true] {
            let reader = Reader::new(&self.resolved, self.toolkit_theme(dark), dark);
            kit::build(&reader, self.family_slots(), dark, None);
            used.extend(reader.into_used());
        }
        Coverage {
            declared: declared(&self.resolved),
            used,
        }
    }
}

// Why: the platform's interface face first (decision 18). The brand's list
// follows it so text still finds a face where none of the platform's is
// installed (a bare container): the brand's embedded files always resolve.
fn interface_list(brand: &str) -> String {
    let mut list: Vec<String> = INTERFACE_FAMILIES
        .iter()
        .map(|family| format!("\"{family}\""))
        .collect();
    if !brand.is_empty() {
        list.push(brand.to_owned());
    }
    list.join(", ")
}
