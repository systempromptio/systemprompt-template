//! The type resources: one size, line height, weight, letter spacing and
//! font role per text style, plus the scales they come from, and the system
//! family to use where the theme bundles no font for a role.

use systemprompt_theme::{FontRole, LeadingStep, ResolvedTheme, TypeStep, WeightStep};

use crate::android_res::{CLOSE, OPEN, dimen, num, xml_header};
use crate::web::Stamp;

/// The font a text style is set in (ruling F-D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Face {
    Body,
    Heading,
    Brand,
    Mono,
}

impl Face {
    pub(crate) const ALL: &'static [Self] = &[Self::Body, Self::Heading, Self::Brand, Self::Mono];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Heading => "heading",
            Self::Brand => "brand",
            Self::Mono => "mono",
        }
    }

    // Why: the theme declares ui, display and mono stacks; headings and the
    // brand mark are set in the display stack.
    pub(crate) const fn role(self) -> FontRole {
        match self {
            Self::Body => FontRole::Ui,
            Self::Heading | Self::Brand => FontRole::Display,
            Self::Mono => FontRole::Mono,
        }
    }

    pub(crate) fn stack(self, theme: &ResolvedTheme) -> &[String] {
        theme.ty.families.get(self.role())
    }

    // Why: Android knows only its generic families, so the last generic name
    // in the stack wins, and a stack with none falls back by role.
    pub(crate) fn system(self, theme: &ResolvedTheme) -> &'static str {
        let generic = ["monospace", "serif", "sans-serif"];
        self.stack(theme)
            .iter()
            .rev()
            .find_map(|name| generic.iter().find(|g| **g == name.as_str()).copied())
            .unwrap_or(if matches!(self, Self::Mono) {
                "monospace"
            } else {
                "sans-serif"
            })
    }
}

// Why: the theme declares sizes, weights, leading and tracking as scales, not
// per style; this row is where each style picks its steps. Headings sit
// tight and semibold, display bold, running text at normal leading.
const STYLES: &[(TypeStep, Face, LeadingStep, WeightStep, &str)] = &[
    (
        TypeStep::Caption,
        Face::Body,
        LeadingStep::Normal,
        WeightStep::Normal,
        "normal",
    ),
    (
        TypeStep::Small,
        Face::Body,
        LeadingStep::Normal,
        WeightStep::Normal,
        "normal",
    ),
    (
        TypeStep::Body,
        Face::Body,
        LeadingStep::Normal,
        WeightStep::Normal,
        "normal",
    ),
    (
        TypeStep::BodyLarge,
        Face::Body,
        LeadingStep::Normal,
        WeightStep::Normal,
        "normal",
    ),
    (
        TypeStep::Title,
        Face::Heading,
        LeadingStep::Snug,
        WeightStep::Semibold,
        "normal",
    ),
    (
        TypeStep::Heading,
        Face::Heading,
        LeadingStep::Tight,
        WeightStep::Semibold,
        "tight",
    ),
    (
        TypeStep::Display,
        Face::Heading,
        LeadingStep::Tight,
        WeightStep::Bold,
        "tight",
    ),
    (
        TypeStep::Mono,
        Face::Mono,
        LeadingStep::Normal,
        WeightStep::Normal,
        "normal",
    ),
];

fn tracking(theme: &ResolvedTheme, key: &str) -> f64 {
    theme
        .ty
        .tracking
        .iter()
        .find(|(name, _)| name.as_str() == key)
        .map_or(0.0, |(_, em)| *em)
}

fn float(out: &mut String, name: &str, value: f64) {
    out.push_str(&format!(
        "    <item name=\"theme_{name}\" format=\"float\" type=\"dimen\">{}</item>\n",
        num(value)
    ));
}

fn integer(out: &mut String, name: &str, value: u16) {
    out.push_str(&format!(
        "    <integer name=\"theme_{name}\">{value}</integer>\n"
    ));
}

fn string(out: &mut String, name: &str, value: &str) {
    out.push_str(&format!(
        "    <string name=\"theme_{name}\" translatable=\"false\">{value}</string>\n"
    ));
}

pub(crate) fn type_xml(theme: &ResolvedTheme, stamp: &Stamp) -> String {
    let ty = &theme.ty;
    let mut out = xml_header(stamp);
    out.push_str(OPEN);
    for (step, face, leading, weight, track) in STYLES {
        let size = *ty.sizes.get(*step);
        let name = format!("type_{step}");
        out.push_str(&format!(
            "    <!-- {step}: {} font, {leading} leading, {weight} weight, {track} tracking -->\n",
            face.name()
        ));
        dimen(
            &mut out,
            &format!("{name}_size"),
            format!("{}sp", num(size)),
        );
        let line = size * *ty.leading.get(*leading);
        dimen(
            &mut out,
            &format!("{name}_line_height"),
            format!("{}sp", num(line)),
        );
        integer(
            &mut out,
            &format!("{name}_weight"),
            *ty.weights.get(*weight),
        );
        float(
            &mut out,
            &format!("{name}_tracking"),
            tracking(theme, track),
        );
        string(&mut out, &format!("{name}_font"), face.name());
    }
    for (name, size) in &ty.extra_sizes {
        dimen(
            &mut out,
            &format!(
                "type_extra_{}_size",
                crate::android_res::snake(name.as_str())
            ),
            format!("{}sp", num(size.max())),
        );
    }
    for step in WeightStep::ALL {
        integer(
            &mut out,
            &format!("font_weight_{step}"),
            *ty.weights.get(*step),
        );
    }
    for step in LeadingStep::ALL {
        float(&mut out, &format!("leading_{step}"), *ty.leading.get(*step));
    }
    for (name, em) in &ty.tracking {
        float(
            &mut out,
            &format!("tracking_{}", crate::android_res::snake(name.as_str())),
            *em,
        );
    }
    for face in Face::ALL {
        string(
            &mut out,
            &format!("font_{}_system", face.name()),
            face.system(theme),
        );
    }
    out.push_str(CLOSE);
    out
}

#[cfg(test)]
#[path = "android_type_tests.rs"]
mod tests;
