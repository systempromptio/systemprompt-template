//! The neutral colours beside the Material slots: every surface, text and
//! border role by its own name, per scheme, and the warm neutral ramp the
//! theme declares (ruling F-D10).

use std::str::FromStr;

use systemprompt_theme_decl::{ResolvedTheme, Role};

use crate::android::android_hex;
use crate::android_res::{CLOSE, OPEN, xml_header};
use crate::error::Error;
use crate::web::Stamp;

pub(crate) const ROLES: &[&str] = &[
    "surface.app",
    "surface.panel",
    "surface.raised",
    "surface.sunken",
    "surface.hover",
    "surface.active",
    "surface.selected",
    "surface.overlay",
    "text.primary",
    "text.secondary",
    "text.muted",
    "text.disabled",
    "border.subtle",
    "border.strong",
    "border.divider",
];

// Why: a theme with no warm ramp (graphite declares none) writes no
// theme_neutral_* colours; the roles above are the names every theme has.
const RAMP: &str = "warm";

pub(crate) fn neutrals_xml(
    theme: &ResolvedTheme,
    stamp: &Stamp,
    dark: bool,
) -> Result<String, Error> {
    let scheme = if dark { &theme.dark } else { &theme.light };
    let mut out = xml_header(stamp);
    out.push_str(OPEN);
    for name in ROLES {
        let role = Role::from_str(name).map_err(Error::Role)?;
        out.push_str(&format!(
            "    <color name=\"theme_role_{}\">{}</color>\n",
            name.replace('.', "_"),
            android_hex(scheme.get(role).srgb)
        ));
    }
    if let Some((_, steps)) = theme.ramps.iter().find(|(name, _)| name.as_str() == RAMP) {
        for (step, colour) in steps {
            out.push_str(&format!(
                "    <color name=\"theme_neutral_{step}\">{}</color>\n",
                android_hex(colour.srgb)
            ));
        }
    }
    out.push_str(CLOSE);
    Ok(out)
}
