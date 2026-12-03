//! The one way the mapping reads a token. Each read is recorded under the
//! token's name, so a test can compare what was read with what the
//! declaration declares (gate G8). Names are `<group>.<key>`, the keys the
//! declaration itself uses. The `css` map is not a token here: it names
//! custom properties for the web and has no meaning to a native view.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use rune::{Color, Shadow, Spring};
use systemprompt_theme::{
    ControlSize, Corners, ElevationLevel, FontRole, GlyphStep, LeadingStep, LoopName, RadiusStep,
    ResolvedTheme, Rgba, Role, SchemeName, ShapeName, SpaceStep, SpringName, SurfaceRole, TypeStep,
    WeightStep,
};

pub(crate) const PAGE: Role = Role::Surface(SurfaceRole::App);

// Why: the extras map also holds the web console's named colours, which no
// native view reads; only these are native tokens (gate G8): the avatar
// tints by prefix, and the ground a grouped page's cards sit on.
pub(crate) const AVATAR_TINT: &str = "avatar-tint-";
pub(crate) const GROUPED_GROUND: &str = "surface-grouped";
const NATIVE_EXTRAS: [&str; 2] = [AVATAR_TINT, GROUPED_GROUND];

pub(crate) struct Reader<'a> {
    theme: &'a ResolvedTheme,
    colors: &'a rune::Theme,
    scheme: SchemeName,
    used: RefCell<BTreeSet<String>>,
}

pub(crate) fn hex(color: Rgba) -> String {
    let alpha = (color.alpha * f64::from(u8::MAX)).round() as u8;
    format!("#{:02x}{:02x}{:02x}{alpha:02x}", color.r, color.g, color.b)
}

fn named<K: Display>(group: &str, keys: impl IntoIterator<Item = K>) -> Vec<String> {
    keys.into_iter()
        .map(|key| format!("{group}.{key}"))
        .collect()
}

// Why: the corner sets are the theme's own names and the shapes an optional
// group, so what is declared depends on the theme. The springs in WEB_ONLY
// and the scene and stagger groups set the web console's timings; the native
// timings are the native bar's own (fixed.rs), so the mapping reads none of
// them.
const WEB_ONLY: [SpringName; 4] = [
    SpringName::Overlay,
    SpringName::Disclosure,
    SpringName::Reflow,
    SpringName::Morph,
];

// Why: the controls' radius is the native bar's own (fixed.rs,
// CONTROL_RADIUS); the declared small radius sets the web console's
// controls, so the mapping does not read it.
const NATIVE_OWN_RADIUS: [RadiusStep; 1] = [RadiusStep::Sm];

pub(crate) fn declared(theme: &ResolvedTheme) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    all.extend(named("corners", theme.corners.keys()));
    all.extend(named(
        "extra",
        theme
            .extras
            .light
            .keys()
            .chain(theme.extras.dark.keys())
            .filter(|key| {
                NATIVE_EXTRAS
                    .iter()
                    .any(|native| key.as_str().starts_with(native))
            }),
    ));
    if theme.shapes.is_some() {
        all.extend(named("shape", ShapeName::ALL));
    }
    all.extend(named("color", Role::all()));
    all.extend(named("space", SpaceStep::ALL));
    all.extend(named(
        "radius",
        RadiusStep::ALL
            .iter()
            .filter(|step| !NATIVE_OWN_RADIUS.contains(*step)),
    ));
    all.extend(named("size", TypeStep::ALL));
    all.extend(named("weight", WeightStep::ALL));
    all.extend(named("leading", LeadingStep::ALL));
    all.extend(named("family", FontRole::ALL));
    all.extend(named("elevation", ElevationLevel::ALL));
    all.extend(named(
        "spring",
        SpringName::ALL
            .iter()
            .filter(|name| !WEB_ONLY.contains(*name)),
    ));
    all.extend(named("loop", LoopName::ALL));
    all.extend(named("glyph", GlyphStep::ALL));
    all.extend(named("glyphs", ["set", "stroke"]));
    all.extend(named("control", ControlSize::ALL));
    all.extend(named("metrics", ["row", "row_tall", "min_hit_target"]));
    all
}

impl<'a> Reader<'a> {
    pub(crate) const fn new(theme: &'a ResolvedTheme, colors: &'a rune::Theme, dark: bool) -> Self {
        let scheme = if dark {
            SchemeName::Dark
        } else {
            SchemeName::Light
        };
        Self {
            theme,
            colors,
            scheme,
            used: RefCell::new(BTreeSet::new()),
        }
    }

    fn mark(&self, group: &str, key: impl Display) {
        self.used.borrow_mut().insert(format!("{group}.{key}"));
    }

    pub(crate) fn into_used(self) -> BTreeSet<String> {
        self.used.into_inner()
    }

    pub(crate) fn color(&self, role: Role) -> Color {
        self.mark("color", role);
        self.colors.color(&role.to_string())
    }

    fn declared_extra(&self, name: &str) -> Option<Rgba> {
        self.mark("extra", name);
        self.theme
            .extras
            .get(self.scheme)
            .iter()
            .find(|(key, _)| key.as_str() == name)
            .map(|(_, color)| color.srgb)
    }

    // Why: an extra the brand does not declare is drawn in the page's
    // colour rather than stopping the app; the coverage test names it.
    pub(crate) fn extra(&self, name: &str) -> Color {
        self.declared_extra(name)
            .map_or_else(|| self.color(PAGE), toolkit_color)
    }

    // Why: a page's ground is opaque, since a pushed page slides over the
    // one it covers. An extra that names a role some colour theme declares
    // translucent is laid over the page here, in sRGB, as core composes the
    // pairs it validates.
    pub(crate) fn ground(&self, name: &str) -> Color {
        let roles = match self.scheme {
            SchemeName::Light => &self.theme.light,
            SchemeName::Dark => &self.theme.dark,
        };
        self.mark("color", PAGE);
        let page = roles.get(PAGE).srgb;
        toolkit_color(self.declared_extra(name).map_or(page, |top| top.over(page)))
    }

    pub(crate) fn space(&self, step: SpaceStep) -> f32 {
        self.mark("space", step);
        *self.theme.space.get(step) as f32
    }

    // Why: Rune's Kit takes one radius per step and has no per-corner slot,
    // so the declared corner set is read as uniform: the top-left corner
    // stands for the step. Both brands declare uniform corners.
    pub(crate) fn radius(&self, step: RadiusStep) -> f32 {
        self.mark("radius", step);
        self.theme.radius.get(step).0[0] as f32
    }

    // Why: a fluid size resolves to its upper bound, the size a desktop
    // window reads.
    pub(crate) fn size(&self, step: TypeStep) -> f32 {
        self.mark("size", step);
        *self.theme.ty.sizes.get(step) as f32
    }

    pub(crate) fn weight(&self, step: WeightStep) -> f32 {
        self.mark("weight", step);
        f32::from(*self.theme.ty.weights.get(step))
    }

    pub(crate) fn leading(&self, step: LeadingStep) -> f32 {
        self.mark("leading", step);
        *self.theme.ty.leading.get(step) as f32
    }

    pub(crate) fn family(&self, role: FontRole) -> &'a [String] {
        self.mark("family", role);
        self.theme.ty.families.get(role)
    }

    pub(crate) fn shadows(&self, level: ElevationLevel) -> Vec<Shadow> {
        self.mark("elevation", level);
        let page = self.color(PAGE);
        self.theme
            .elevation_for(self.scheme)
            .get(level)
            .iter()
            .map(|shadow| Shadow {
                x: shadow.x as f32,
                y: shadow.y as f32,
                blur: shadow.blur as f32,
                spread: shadow.spread as f32,
                color: rune::theme::for_blend(toolkit_color(shadow.color), page),
                inset: shadow.inset,
            })
            .collect()
    }

    pub(crate) fn spring(&self, name: SpringName) -> Spring {
        self.mark("spring", name);
        let spring = self.theme.motion.springs.get(name);
        Spring {
            duration: spring.duration as f32,
            bounce: spring.bounce as f32,
        }
    }

    pub(crate) fn period(&self, name: LoopName) -> f32 {
        self.mark("loop", name);
        self.theme.motion.loops.get(name).period as f32
    }

    pub(crate) fn glyph(&self, step: GlyphStep) -> f32 {
        self.mark("glyph", step);
        *self.theme.glyphs.sizes.get(step) as f32
    }

    pub(crate) fn stroke(&self) -> f32 {
        self.mark("glyphs", "stroke");
        self.theme.glyphs.stroke as f32
    }

    pub(crate) fn icon_set(&self) -> String {
        self.mark("glyphs", "set");
        self.theme.glyphs.set.clone()
    }

    pub(crate) fn control(&self, size: ControlSize) -> f32 {
        self.mark("control", size);
        *self.theme.metrics.control.get(size) as f32
    }

    pub(crate) fn row(&self) -> f32 {
        self.mark("metrics", "row");
        self.theme.metrics.row as f32
    }

    pub(crate) fn row_tall(&self) -> f32 {
        self.mark("metrics", "row_tall");
        self.theme.metrics.row_tall as f32
    }

    pub(crate) fn min_hit_target(&self) -> f32 {
        self.mark("metrics", "min_hit_target");
        self.theme.metrics.min_hit_target as f32
    }

    pub(crate) fn corners(&self) -> BTreeMap<String, [f32; 4]> {
        self.theme
            .corners
            .iter()
            .map(|(name, set)| {
                self.mark("corners", name);
                (name.as_str().to_owned(), quad(*set))
            })
            .collect()
    }

    pub(crate) fn shape(&self, shape: ShapeName) -> Option<[f32; 4]> {
        let set = self.theme.shapes.as_ref()?;
        self.mark("shape", shape);
        Some(quad(*set.get(shape)))
    }
}

fn quad(corners: Corners) -> [f32; 4] {
    corners.0.map(|radius| radius as f32)
}

// Why: the hex form is the one Rune parses; it always round-trips, so a
// failure here is a bug in `hex`, not bad input.
pub(crate) fn toolkit_color(color: Rgba) -> Color {
    rune::theme::hex(&hex(color)).unwrap_or_else(|| unreachable!("hex() writes #rrggbbaa"))
}
