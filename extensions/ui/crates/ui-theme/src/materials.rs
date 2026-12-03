//! Fluent's materials and the signature moments' strengths for one scheme,
//! from the kit's palette and the constants in `fixed`.

use rune::Color;
use rune_kit::Kit;

use crate::ext::{Effects, Materials};
use crate::fixed::{
    GLOW_DARK, GLOW_LIGHT, GLOW_REACH, HALO_DARK, HALO_LIGHT, MATERIAL_BLUR, MATERIAL_OVERLAY_DARK,
    MATERIAL_OVERLAY_LIGHT, OVERLAY_RADIUS, SHEEN_BAND, SHEEN_DARK, SHEEN_LIGHT, SHEEN_PERIOD,
    WASH_DARK, WASH_LIGHT,
};

const fn per_scheme(dark: bool, light: f32, dark_value: f32) -> f32 {
    if dark { dark_value } else { light }
}

// Why: only the chrome and the window ground show the material; content is
// the opaque app ground, so text on it has a measurable contrast over any
// wallpaper.
pub(crate) const fn materials(kit: &Kit) -> Materials {
    let dark = kit.dark;
    Materials {
        ground: Color::TRANSPARENT,
        surface: kit.c.bg_base,
        overlay_tint: per_scheme(dark, MATERIAL_OVERLAY_LIGHT, MATERIAL_OVERLAY_DARK),
        overlay_blur: MATERIAL_BLUR,
        overlay_radius: OVERLAY_RADIUS,
    }
}

// Why: the sheen is the accent's text colour in light, where it darkens a
// little, and the muted text in dark, where it adds light; the wash and the
// glow are the accent fill, the colour a system accent replaces.
pub(crate) const fn effects(kit: &Kit) -> Effects {
    let c = &kit.c;
    let dark = kit.dark;
    Effects {
        sheen: if dark { c.text_muted } else { c.text_accent },
        sheen_strength: per_scheme(dark, SHEEN_LIGHT, SHEEN_DARK),
        sheen_period: SHEEN_PERIOD,
        sheen_band: SHEEN_BAND,
        wash: [c.bg_accent, c.border_focus, c.icon_accent],
        wash_strength: per_scheme(dark, WASH_LIGHT, WASH_DARK),
        glow: c.bg_accent,
        glow_strength: per_scheme(dark, GLOW_LIGHT, GLOW_DARK),
        glow_reach: GLOW_REACH,
        halo_strength: per_scheme(dark, HALO_LIGHT, HALO_DARK),
    }
}
