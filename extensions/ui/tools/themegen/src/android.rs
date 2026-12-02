//! The Android colour resources: every colour the design module reads, light
//! in values/ and dark in values-night/, plus the theme digest string.

use std::str::FromStr;

use systemprompt_theme::{ResolvedTheme, Rgba, Role, SchemeName};

use crate::android_pairs::{drawn_pairs, role_of};
use crate::android_res::xml_header;
use crate::error::Error;
use crate::web::Stamp;

/// Where one Android colour comes from in the theme.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Source {
    Role(&'static str),
    Extra(&'static str),
    // Why: a solid stand-in for a translucent role (the scrim).
    Solid(&'static Self),
    // Why: a translucent tint flattened onto its ground, for an opaque slot.
    Over(&'static Self, &'static Self),
    // Why: one source in the light scheme, another in the dark.
    Scheme {
        light: &'static Self,
        dark: &'static Self,
    },
}

const APP: Source = Source::Role("surface.app");

// Why: one row per resource, so the mapping is data. A Material slot with no
// theme role of its own is derived here and only here: the status containers
// composite the tone's translucent bg over surface.app, the scrim drops the
// overlay's alpha, and denied (no status tone) uses the purple extras.
pub(crate) const ANDROID: &[(&str, Source)] = &[
    ("primary", Source::Role("accent.fill")),
    ("on_primary", Source::Role("text.on_accent")),
    ("primary_container", Source::Role("accent.subtle")),
    ("on_primary_container", Source::Role("text.accent")),
    ("inverse_primary", Source::Role("accent.base")),
    ("secondary", Source::Role("text.primary")),
    ("on_secondary", APP),
    ("secondary_container", Source::Role("surface.active")),
    ("on_secondary_container", Source::Role("text.primary")),
    ("tertiary", Source::Role("status.info.fg")),
    ("on_tertiary", APP),
    (
        "tertiary_container",
        Source::Over(&Source::Role("status.info.bg"), &APP),
    ),
    ("on_tertiary_container", Source::Role("text.primary")),
    ("error", Source::Role("status.danger.fg")),
    ("on_error", APP),
    (
        "error_container",
        Source::Over(&Source::Role("status.danger.bg"), &APP),
    ),
    ("on_error_container", Source::Role("text.primary")),
    ("background", APP),
    ("on_background", Source::Role("text.primary")),
    ("surface", APP),
    ("on_surface", Source::Role("text.primary")),
    ("surface_variant", Source::Role("surface.sunken")),
    ("on_surface_variant", Source::Role("text.secondary")),
    ("surface_tint", Source::Role("accent.base")),
    ("inverse_surface", Source::Role("text.primary")),
    ("inverse_on_surface", APP),
    ("outline", Source::Role("border.strong")),
    ("outline_variant", Source::Role("border.divider")),
    ("scrim", Source::Solid(&Source::Role("surface.overlay"))),
    ("surface_bright", Source::Role("surface.raised")),
    ("surface_dim", Source::Role("surface.sunken")),
    ("surface_container_lowest", Source::Role("surface.raised")),
    ("surface_container_low", Source::Role("surface.panel")),
    ("surface_container", Source::Role("surface.sunken")),
    ("surface_container_high", Source::Role("surface.hover")),
    ("surface_container_highest", Source::Role("surface.active")),
    ("brand", Source::Role("accent.base")),
    ("on_brand", Source::Role("text.on_accent")),
    ("accent_text", Source::Role("text.accent")),
    ("status_running_fg", Source::Role("status.info.fg")),
    (
        "status_running_container",
        Source::Over(&Source::Role("status.info.bg"), &APP),
    ),
    (
        "status_running_on_container",
        Source::Role("status.info.fg"),
    ),
    ("status_waiting_fg", Source::Role("status.warning.fg")),
    (
        "status_waiting_container",
        Source::Over(&Source::Role("status.warning.bg"), &APP),
    ),
    (
        "status_waiting_on_container",
        Source::Role("status.warning.fg"),
    ),
    ("status_succeeded_fg", Source::Role("status.success.fg")),
    (
        "status_succeeded_container",
        Source::Over(&Source::Role("status.success.bg"), &APP),
    ),
    (
        "status_succeeded_on_container",
        Source::Role("status.success.fg"),
    ),
    ("status_failed_fg", Source::Role("status.danger.fg")),
    (
        "status_failed_container",
        Source::Over(&Source::Role("status.danger.bg"), &APP),
    ),
    (
        "status_failed_on_container",
        Source::Role("status.danger.fg"),
    ),
    ("status_denied_fg", DENIED),
    (
        "status_denied_container",
        Source::Over(&Source::Extra("badge-purple-dim"), &APP),
    ),
    ("status_denied_on_container", DENIED),
];

const DENIED: Source = Source::Scheme {
    light: &Source::Extra("chart-purple"),
    dark: &Source::Extra("badge-purple"),
};

impl Source {
    pub(crate) fn resolve(self, theme: &ResolvedTheme, dark: bool) -> Result<Rgba, Error> {
        Ok(match self {
            Self::Role(name) => {
                let role = Role::from_str(name).map_err(Error::Role)?;
                let scheme = if dark { &theme.dark } else { &theme.light };
                scheme.get(role).srgb
            },
            Self::Extra(name) => {
                let extras = if dark {
                    &theme.extras.dark
                } else {
                    &theme.extras.light
                };
                extras
                    .iter()
                    .find(|(key, _)| key.as_str() == name)
                    .map(|(_, colour)| colour.srgb)
                    .ok_or(Error::Extra(name))?
            },
            Self::Solid(inner) => Rgba {
                alpha: 1.0,
                ..inner.resolve(theme, dark)?
            },
            Self::Over(top, ground) => top.resolve(theme, dark)?.over(ground.resolve(theme, dark)?),
            Self::Scheme { light, dark: night } => {
                let source = if dark { night } else { light };
                source.resolve(theme, dark)?
            },
        })
    }

    fn describe(self) -> String {
        match self {
            Self::Role(name) | Self::Extra(name) => name.to_owned(),
            Self::Solid(inner) => format!("{} without alpha", inner.describe()),
            Self::Over(top, ground) => format!("{} over {}", top.describe(), ground.describe()),
            Self::Scheme { light, dark } => {
                format!("light {}, dark {}", light.describe(), dark.describe())
            },
        }
    }
}

pub(crate) fn android_hex(colour: Rgba) -> String {
    let [r, g, b] = colour.bytes();
    if colour.is_opaque() {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        let alpha = (colour.alpha.clamp(0.0, 1.0) * 255.0).round();
        format!("#{alpha:02X}{r:02X}{g:02X}{b:02X}", alpha = alpha as u8)
    }
}

pub(crate) fn colours_xml(
    theme: &ResolvedTheme,
    stamp: &Stamp,
    dark: bool,
) -> Result<String, Error> {
    let mut out = xml_header(stamp);
    // Why: the theme declares every colour role and the app uses a few, as
    // with every other generated resource file.
    out.push_str(
        "<resources xmlns:tools=\"http://schemas.android.com/tools\" tools:ignore=\"UnusedResources\">\n",
    );
    for (name, source) in ANDROID {
        let colour = source.resolve(theme, dark)?;
        out.push_str(&format!(
            "    <!-- {} -->\n    <color name=\"theme_{name}\">{}</color>\n",
            source.describe(),
            android_hex(colour)
        ));
    }
    out.push_str("</resources>\n");
    Ok(out)
}

// Why: nothing in the app reads the digest; it is there for gate G9 and the
// design module's digest test, so lint must not call it unused.
pub(crate) fn digest_xml(stamp: &Stamp) -> String {
    format!(
        "{}<resources xmlns:tools=\"http://schemas.android.com/tools\">\n    <string name=\"theme_digest\" translatable=\"false\" tools:ignore=\"UnusedResources\">{}</string>\n</resources>\n",
        xml_header(stamp),
        stamp.digest
    )
}

// Why: the design module's contrast test accepts a pair below AA only where
// the theme waives it. Only the theme's waivers for a pair the phone draws
// are written, so a waiver kept for another surface never reaches the phone.
pub(crate) fn waivers_xml(theme: &ResolvedTheme, stamp: &Stamp, dark: bool) -> String {
    let drawn: Vec<(&str, &str)> = drawn_pairs()
        .iter()
        .filter_map(|(fg, bg, _)| Some((role_of(fg)?, role_of(bg)?)))
        .collect();
    let scheme = if dark { &theme.dark } else { &theme.light };
    let mut out = xml_header(stamp);
    out.push_str("<resources xmlns:tools=\"http://schemas.android.com/tools\">\n");
    out.push_str("    <string-array name=\"theme_waivers\" translatable=\"false\" tools:ignore=\"UnusedResources,InconsistentArrays\">\n");
    for waiver in theme
        .waivers
        .iter()
        .filter(|w| matches!(w.scheme, SchemeName::Dark) == dark)
        .filter(|w| {
            drawn
                .iter()
                .any(|(fg, bg)| w.fg.to_string() == *fg && w.bg.to_string() == *bg)
        })
    {
        out.push_str(&format!(
            "        <item>{} {} {} {} {}</item>\n",
            waiver.fg,
            waiver.bg,
            waiver.floor,
            android_hex(scheme.get(waiver.fg).srgb),
            android_hex(scheme.get(waiver.bg).srgb)
        ));
    }
    out.push_str("    </string-array>\n</resources>\n");
    out
}

#[cfg(test)]
#[path = "android_tests.rs"]
mod tests;
